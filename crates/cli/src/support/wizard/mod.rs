//! The fullscreen create wizard shared by `server create` and
//! `instance create`: edition → flavor → version → name → settings → confirm,
//! then provisioning progress in the same session. Esc walks back, and given
//! arguments prefill and skip steps.

mod driver;
mod view;

use std::borrow::Cow;
use std::collections::HashMap;

use anyhow::Result;
use client::proto::entry::KeyKind;
use client::proto::error::EntryKind;
use client::proto::game::{ConfigEntry, Edition, EditionCatalogue, GameVersion, ProvisionProgress};
use client::proto::instance::InstanceInfo;
use client::proto::server::{ServerCreateParams, ServerDone};
use client::Client;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

use crate::support::catalogue::{edition_label, flavor_detail, flavor_label, version_item};
use crate::support::names::Names;
use crate::ui::components::{Picker, SelectList, TextInput};
use crate::ui::session::{self, Flow, Screen};
use driver::{drive, AppEvent, InstanceCreate, Request};

#[derive(Clone)]
enum FieldKind {
    Text,
    Number,
    Choice(Vec<String>),
}

/// The slot for a server's listed name; the chosen edition's `nameKey` replaces
/// it, and it is dropped when the edition has none.
pub const NAME_FIELD: &str = "listed-name";

/// One settings row, prefilled from the command's flags. An empty value is not
/// sent, and `hint` says where the default comes from. The game's own defaults
/// are not spelled out: they vary per version.
#[derive(Clone)]
pub struct Field {
    key: Cow<'static, str>,
    label: &'static str,
    hint: &'static str,
    kind: FieldKind,
    value: String,
}

impl Field {
    fn new(
        key: &'static str,
        label: &'static str,
        hint: &'static str,
        kind: FieldKind,
        value: Option<String>,
    ) -> Field {
        Field {
            key: key.into(),
            label,
            hint,
            kind,
            value: value.unwrap_or_default(),
        }
    }

    pub fn text(
        key: &'static str,
        label: &'static str,
        hint: &'static str,
        value: Option<String>,
    ) -> Field {
        Field::new(key, label, hint, FieldKind::Text, value)
    }

    pub fn number(
        key: &'static str,
        label: &'static str,
        hint: &'static str,
        value: Option<String>,
    ) -> Field {
        Field::new(key, label, hint, FieldKind::Number, value)
    }

    pub fn choice(
        key: &'static str,
        label: &'static str,
        hint: &'static str,
        options: &[&str],
        value: Option<String>,
    ) -> Field {
        let options = options.iter().map(|o| o.to_string()).collect();
        Field::new(key, label, hint, FieldKind::Choice(options), value)
    }
}

/// The per-edition catalogues, the argument prefills and the settings fields.
/// With several catalogues and no `edition`, the wizard asks.
pub struct WizardSeed {
    pub kind: EntryKind,
    pub catalogues: Vec<EditionCatalogue>,
    pub edition: Option<Edition>,
    pub flavor: Option<String>,
    pub version: Option<String>,
    pub name: Option<String>,
    pub loader: Option<String>,
    pub eula: bool,
    pub fields: Vec<Field>,
    /// `--prop KEY=VALUE` passthrough, applied after the settings fields.
    pub extra: Vec<ConfigEntry>,
}

pub enum WizardOutcome {
    Server(Box<ServerDone>),
    Instance(Box<InstanceInfo>),
}

/// Run the create wizard; `None` when the user backed out.
pub async fn run(client: &Client, seed: WizardSeed) -> Result<Option<WizardOutcome>> {
    let kind = seed.kind;
    let (request_tx, request_rx) = unbounded_channel();
    let (event_tx, event_rx) = unbounded_channel();
    let screen = WizardScreen::new(seed, request_tx);
    let driver = drive(client, kind, request_rx, event_tx);
    let (outcome, ()) = tokio::join!(session::run_async(screen, Some(event_rx)), driver);
    outcome
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Edition,
    Flavor,
    Version,
    Name,
    Settings,
    Confirm,
    Working,
}

const STEPS: [Step; 6] = [
    Step::Edition,
    Step::Flavor,
    Step::Version,
    Step::Name,
    Step::Settings,
    Step::Confirm,
];

struct WizardScreen {
    seed: WizardSeed,
    requests: UnboundedSender<Request>,

    step: usize,
    first_step: usize,
    edition: Edition,
    edition_list: SelectList,
    flavor_list: SelectList,
    flavor: String,
    versions: HashMap<(&'static str, String), Vec<GameVersion>>,
    picker: Option<Picker>,
    version: String,
    name: TextInput,
    fields: Vec<Field>,
    settings_cursor: usize,
    editing: Option<TextInput>,
    eula: bool,
    status: Option<String>,
    progress: Option<ProvisionProgress>,
}

impl WizardScreen {
    fn new(seed: WizardSeed, requests: UnboundedSender<Request>) -> Self {
        let edition = seed
            .edition
            .or_else(|| seed.catalogues.first().map(|c| c.edition))
            .unwrap_or_default();
        let edition_labels = seed
            .catalogues
            .iter()
            .map(|c| edition_label(c.edition).to_string())
            .collect();
        let mut screen = WizardScreen {
            edition,
            edition_list: SelectList::new(edition_labels),
            flavor_list: SelectList::new(Vec::new()),
            flavor: seed.flavor.clone().unwrap_or_default(),
            version: seed.version.clone().unwrap_or_default(),
            name: TextInput::with_text(seed.name.as_deref().unwrap_or("")),
            fields: seed.fields.clone(),
            eula: seed.eula || seed.kind == EntryKind::Instance,
            seed,
            requests,
            step: 0,
            first_step: 0,
            versions: HashMap::new(),
            picker: None,
            settings_cursor: 0,
            editing: None,
            status: None,
            progress: None,
        };
        screen.flavor_list = screen.flavor_select();
        let mut first = 0;
        if screen.seed.edition.is_some() || !screen.asks_edition() {
            first = 1;
            if !screen.flavor.is_empty() {
                first = 2;
                if !screen.version.is_empty() {
                    first = 3;
                }
            }
        }
        screen.fields = screen.applicable_fields();
        screen.step = first;
        screen.first_step = first;
        screen.entered_step();
        screen
    }

    fn current(&self) -> Step {
        match self.step {
            i if i < STEPS.len() => STEPS[i],
            _ => Step::Working,
        }
    }

    fn asks_edition(&self) -> bool {
        self.seed.catalogues.len() > 1
    }

    fn catalogue(&self) -> Option<&EditionCatalogue> {
        self.seed
            .catalogues
            .iter()
            .find(|c| c.edition == self.edition)
    }

    fn flavor_select(&self) -> SelectList {
        let flavors = self
            .catalogue()
            .map(|c| c.flavors.as_slice())
            .unwrap_or(&[]);
        SelectList::new(flavors.iter().map(flavor_label).collect())
            .with_details(flavors.iter().map(flavor_detail).collect())
    }

    fn version_key(&self) -> (&'static str, String) {
        (edition_label(self.edition), self.flavor.clone())
    }

    /// The seed's fields held to the chosen edition's rules: a key the edition
    /// has no rule for is dropped when it is a JVM setting, and a choice takes
    /// the edition's own values.
    fn applicable_fields(&self) -> Vec<Field> {
        let catalogue = self.catalogue();
        let rules = catalogue.map(|c| c.rules.as_slice()).unwrap_or(&[]);
        let name_key = catalogue.and_then(|c| c.name_key.as_deref());
        let rule = |key: &str| rules.iter().find(|r| r.key == key);
        self.seed
            .fields
            .iter()
            .filter(|f| f.key != "memory" || rule("memory").is_some())
            .filter(|f| f.key != NAME_FIELD || name_key.is_some())
            .map(|f| {
                let mut field = f.clone();
                if field.key == NAME_FIELD {
                    if let Some(key) = name_key {
                        field.key = Cow::Owned(key.to_string());
                    }
                }
                if let (FieldKind::Choice(options), Some(KeyKind::Choice { values })) =
                    (&mut field.kind, rule(&field.key).map(|r| &r.kind))
                {
                    *options = values.clone();
                }
                field
            })
            .collect()
    }

    fn default_name(&self) -> String {
        let names = Names::of(
            self.seed
                .catalogues
                .iter()
                .flat_map(|catalogue| catalogue.flavors.iter().map(|f| f.id.clone())),
        );
        format!("{}-{}", names.show(&self.flavor), self.version)
    }

    fn chosen_name(&self) -> String {
        if self.name.is_empty() {
            self.default_name()
        } else {
            self.name.text().trim().to_string()
        }
    }

    fn entered_step(&mut self) {
        self.status = None;
        if self.current() == Step::Version {
            match self.versions.get(&self.version_key()) {
                Some(versions) => self.picker = Some(version_picker(versions)),
                None => {
                    self.picker = None;
                    let _ = self.requests.send(Request::Versions {
                        edition: self.edition,
                        flavor: self.flavor.clone(),
                    });
                }
            }
        }
    }

    fn advance(&mut self) {
        if self.step + 1 < STEPS.len() {
            self.step += 1;
            self.entered_step();
        }
    }

    /// Esc: cancel an edit, else one step back; backing past the first
    /// unprefilled step cancels the wizard.
    fn back(&mut self) -> Flow<Option<WizardOutcome>> {
        if self.editing.take().is_some() {
            return Flow::Continue;
        }
        if self.step == self.first_step {
            return Flow::Done(None);
        }
        self.step -= 1;
        self.entered_step();
        Flow::Continue
    }

    fn validate_settings(&self) -> Result<(), String> {
        for field in &self.fields {
            if field.value.is_empty() {
                continue;
            }
            match &field.kind {
                FieldKind::Number => {
                    if field.value.parse::<u32>().is_err() {
                        return Err(format!("{} must be a number", field.label));
                    }
                }
                FieldKind::Choice(options) => {
                    if !options.contains(&field.value) {
                        return Err(format!(
                            "{} must be one of {}",
                            field.label,
                            options.join(", ")
                        ));
                    }
                }
                FieldKind::Text => {}
            }
        }
        Ok(())
    }

    fn field_value(&self, key: &str) -> String {
        self.fields
            .iter()
            .find(|f| f.key == key)
            .map(|f| f.value.clone())
            .unwrap_or_default()
    }

    fn config_entries(&self) -> Vec<ConfigEntry> {
        let mut config = Vec::new();
        for field in &self.fields {
            if field.key == "port" || field.value.is_empty() {
                continue;
            }
            config.push(ConfigEntry {
                key: field.key.to_string(),
                value: field.value.clone(),
            });
        }
        config.extend(self.seed.extra.iter().cloned());
        config
    }

    fn create(&mut self) {
        let name = self.chosen_name();
        match self.seed.kind {
            EntryKind::Server => {
                let port = self.field_value("port").parse::<u16>().ok();
                let params = ServerCreateParams {
                    name,
                    edition: self.edition,
                    flavor: self.flavor.clone(),
                    version: self.version.clone(),
                    loader_version: self.seed.loader.clone(),
                    eula: true,
                    port,
                    config: self.config_entries(),
                    id: String::new(),
                };
                let _ = self.requests.send(Request::CreateServer(Box::new(params)));
            }
            EntryKind::Instance => {
                let _ = self
                    .requests
                    .send(Request::CreateInstance(Box::new(InstanceCreate {
                        name,
                        flavor: self.flavor.clone(),
                        version: self.version.clone(),
                        loader: self.seed.loader.clone(),
                        config: self.config_entries(),
                    })));
            }
        }
        self.progress = None;
        self.step = STEPS.len();
    }

    fn on_key_settings(&mut self, key: KeyEvent) {
        if self.editing.is_some() {
            if key.code == KeyCode::Enter {
                let value = self.editing.take().expect("editing").take();
                self.fields[self.settings_cursor].value = value.trim().to_string();
            } else if let Some(editing) = self.editing.as_mut() {
                editing.on_key(&key);
            }
            return;
        }
        let rows = self.fields.len() + 1;
        match key.code {
            KeyCode::Up => self.settings_cursor = self.settings_cursor.saturating_sub(1),
            KeyCode::Down => self.settings_cursor = (self.settings_cursor + 1).min(rows - 1),
            KeyCode::Enter | KeyCode::Char(' ') => {
                if self.settings_cursor == self.fields.len() {
                    if key.code == KeyCode::Enter {
                        match self.validate_settings() {
                            Ok(()) => self.advance(),
                            Err(message) => self.status = Some(message),
                        }
                    }
                    return;
                }
                let field = &mut self.fields[self.settings_cursor];
                match &field.kind {
                    FieldKind::Choice(options) => {
                        let next = match options.iter().position(|o| *o == field.value) {
                            Some(i) if i + 1 < options.len() => options[i + 1].clone(),
                            Some(_) => String::new(),
                            None => options[0].clone(),
                        };
                        field.value = next;
                    }
                    FieldKind::Text | FieldKind::Number => {
                        if key.code == KeyCode::Enter {
                            self.editing = Some(TextInput::with_text(&field.value));
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

impl Screen for WizardScreen {
    type Event = AppEvent;
    type Outcome = Option<WizardOutcome>;

    fn on_event(&mut self, event: AppEvent) -> Flow<Self::Outcome> {
        match event {
            AppEvent::Versions {
                edition,
                flavor,
                versions,
            } => {
                let key = (edition_label(edition), flavor);
                if self.current() == Step::Version && key == self.version_key() {
                    self.picker = Some(version_picker(&versions));
                }
                self.versions.insert(key, versions);
            }
            AppEvent::Progress(progress) => {
                if self.current() == Step::Working {
                    self.progress = Some(progress);
                }
            }
            AppEvent::ServerCreated(info) => {
                return Flow::Done(Some(WizardOutcome::Server(info)));
            }
            AppEvent::InstanceCreated(info) => {
                return Flow::Done(Some(WizardOutcome::Instance(info)));
            }
            AppEvent::Failed { message } => match self.current() {
                Step::Working => {
                    self.status = Some(message);
                    self.step = STEPS.len() - 1;
                }
                _ => self.status = Some(message),
            },
        }
        Flow::Continue
    }

    fn on_key(&mut self, key: KeyEvent) -> Flow<Self::Outcome> {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return match self.current() {
                Step::Working => Flow::Continue,
                _ => Flow::Done(None),
            };
        }
        match self.current() {
            Step::Edition => match key.code {
                KeyCode::Esc => return self.back(),
                KeyCode::Enter => {
                    if let Some(catalogue) = self.seed.catalogues.get(self.edition_list.selected())
                    {
                        self.edition = catalogue.edition;
                        if !catalogue.flavors.iter().any(|f| f.id == self.flavor) {
                            self.flavor.clear();
                            self.version.clear();
                        }
                        self.flavor_list = self.flavor_select();
                        self.fields = self.applicable_fields();
                        self.advance();
                    }
                }
                _ => {
                    self.edition_list.on_key(&key);
                }
            },
            Step::Flavor => match key.code {
                KeyCode::Esc => return self.back(),
                KeyCode::Enter => {
                    let flavors = self
                        .catalogue()
                        .map(|c| c.flavors.as_slice())
                        .unwrap_or(&[]);
                    if let Some(flavor) = flavors.get(self.flavor_list.selected()) {
                        self.flavor = flavor.id.clone();
                        self.advance();
                    }
                }
                _ => {
                    self.flavor_list.on_key(&key);
                }
            },
            Step::Version => match key.code {
                KeyCode::Esc => return self.back(),
                KeyCode::Enter => {
                    if let Some(picker) = &self.picker {
                        if let Some(index) = picker.selected() {
                            self.version = self.versions[&self.version_key()][index].id.clone();
                            self.advance();
                        }
                    }
                }
                _ => {
                    if let Some(picker) = self.picker.as_mut() {
                        picker.on_key(&key);
                    }
                }
            },
            Step::Name => match key.code {
                KeyCode::Esc => return self.back(),
                KeyCode::Enter => self.advance(),
                _ => {
                    self.name.on_key(&key);
                }
            },
            Step::Settings => match key.code {
                KeyCode::Esc => return self.back(),
                _ => self.on_key_settings(key),
            },
            Step::Confirm => match key.code {
                KeyCode::Esc => return self.back(),
                KeyCode::Char(' ') if self.seed.kind == EntryKind::Server => {
                    self.eula = !self.eula;
                }
                KeyCode::Enter => {
                    if self.eula {
                        self.create();
                    } else {
                        self.status =
                            Some("accept the Minecraft EULA to continue (space toggles)".into());
                    }
                }
                _ => {}
            },
            Step::Working => {}
        }
        Flow::Continue
    }

    fn draw(&mut self, frame: &mut Frame) {
        self.render(frame);
    }
}

fn version_picker(versions: &[GameVersion]) -> Picker {
    Picker::new(versions.iter().map(version_item).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use client::proto::entry::KeyRule;
    use client::proto::game::Flavor;

    fn catalogue(edition: Edition, rules: Vec<KeyRule>) -> EditionCatalogue {
        EditionCatalogue {
            edition,
            rules,
            flavors: vec![Flavor {
                id: "vanilla".into(),
                ..Default::default()
            }],
            name_key: Some(
                match edition {
                    Edition::Java => "motd",
                    Edition::Bedrock => "server-name",
                }
                .into(),
            ),
        }
    }

    fn bedrock_rules() -> Vec<KeyRule> {
        vec![KeyRule {
            key: "gamemode".into(),
            kind: KeyKind::Choice {
                values: vec!["survival".into(), "creative".into()],
            },
        }]
    }

    fn screen(catalogues: Vec<EditionCatalogue>, edition: Option<Edition>) -> WizardScreen {
        let (tx, _rx) = unbounded_channel();
        let seed = WizardSeed {
            kind: EntryKind::Server,
            catalogues,
            edition,
            flavor: None,
            version: None,
            name: None,
            loader: None,
            eula: false,
            fields: vec![
                Field::text("memory", "memory", "", None),
                Field::text(NAME_FIELD, "motd", "", None),
                Field::choice("gamemode", "gamemode", "", &["survival", "spectator"], None),
            ],
            extra: Vec::new(),
        };
        WizardScreen::new(seed, tx)
    }

    #[test]
    fn the_edition_step_is_asked_only_among_several_unnamed_editions() {
        let one = || vec![catalogue(Edition::Java, vec![])];
        let both = || {
            vec![
                catalogue(Edition::Java, vec![]),
                catalogue(Edition::Bedrock, bedrock_rules()),
            ]
        };
        for (catalogues, named, step, edition) in [
            (both(), None, Step::Edition, Edition::Java),
            (one(), None, Step::Flavor, Edition::Java),
            (
                both(),
                Some(Edition::Bedrock),
                Step::Flavor,
                Edition::Bedrock,
            ),
        ] {
            let screen = screen(catalogues, named);
            assert_eq!((screen.current(), screen.edition), (step, edition));
        }
    }

    #[test]
    fn fields_follow_the_chosen_editions_rules() {
        let s = screen(
            vec![catalogue(Edition::Bedrock, bedrock_rules())],
            Some(Edition::Bedrock),
        );
        let fields = s.applicable_fields();
        let keys: Vec<_> = fields.iter().map(|f| f.key.as_ref()).collect();
        assert_eq!(keys, ["server-name", "gamemode"]);
        match &fields[1].kind {
            FieldKind::Choice(options) => assert_eq!(options, &["survival", "creative"]),
            _ => panic!("gamemode stays a choice"),
        }
    }
}
