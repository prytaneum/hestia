//! Drawing the wizard's steps; nothing here changes what was chosen.

use client::proto::error::EntryKind;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use super::{Step, WizardScreen, STEPS};
use crate::support::catalogue::edition_label;
use crate::ui::components::working::draw_working;

const EULA_URL: &str = "https://aka.ms/MinecraftEULA";

fn step_label(step: Step) -> &'static str {
    match step {
        Step::Edition => "edition",
        Step::Flavor => "flavor",
        Step::Version => "version",
        Step::Name => "name",
        Step::Settings => "settings",
        Step::Confirm => "confirm",
        Step::Working => "",
    }
}

fn dim() -> Style {
    Style::default().fg(Color::DarkGray)
}

fn accent() -> Style {
    Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

fn hint(frame: &mut Frame, area: Rect, text: &str) {
    frame.render_widget(Paragraph::new(Line::from(text)).style(dim()), area);
}

impl WizardScreen {
    pub(super) fn render(&mut self, frame: &mut Frame) {
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        self.draw_breadcrumb(frame, header);

        match self.current() {
            Step::Edition => {
                self.edition_list.render(frame, body);
                hint(frame, footer, "↑/↓ move · enter next · esc cancel");
            }
            Step::Flavor => {
                self.flavor_list.render(frame, body);
                hint(frame, footer, "↑/↓ move · enter next · esc cancel");
            }
            Step::Version => {
                match self.picker.as_mut() {
                    Some(picker) => picker.render(frame, body, "version"),
                    None => frame.render_widget(
                        Paragraph::new(Line::styled("fetching versions…", dim())),
                        body,
                    ),
                }
                hint(
                    frame,
                    footer,
                    "type to filter · tab snapshots · enter next · esc back",
                );
            }
            Step::Name => {
                let [row, _] =
                    Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(body);
                let label = Span::styled("name: ", Style::default().fg(Color::Cyan));
                let [label_area, field_area] = Layout::horizontal([
                    Constraint::Length(label.width() as u16),
                    Constraint::Min(0),
                ])
                .areas(row);
                frame.render_widget(Paragraph::new(label), label_area);
                self.name.render(frame, field_area);
                if self.name.is_empty() {
                    frame.render_widget(
                        Paragraph::new(self.default_name()).style(dim()),
                        field_area,
                    );
                }
                hint(frame, footer, "enter next · esc back");
            }
            Step::Settings => {
                self.draw_settings(frame, body);
                let text = match self.editing.is_some() {
                    true => "enter accept · esc cancel edit",
                    false => "↑/↓ move · enter edit/next · space cycle · esc back",
                };
                hint(frame, footer, text);
            }
            Step::Confirm => {
                self.draw_confirm(frame, body);
                let text = match self.seed.kind {
                    EntryKind::Server => "enter create · space toggle eula · esc back",
                    EntryKind::Instance => "enter create · esc back",
                };
                hint(frame, footer, text);
            }
            Step::Working => {
                let label = match self.seed.kind {
                    EntryKind::Server => "provisioning",
                    EntryKind::Instance => "creating",
                };
                draw_working(frame, label, self.progress.as_ref());
            }
        }
    }

    fn draw_breadcrumb(&self, frame: &mut Frame, area: Rect) {
        let mut spans = vec![
            Span::styled(format!("create {}", self.seed.kind), accent()),
            Span::styled(" · ", dim()),
        ];
        for (i, step) in STEPS.iter().enumerate() {
            if *step == Step::Edition && !self.asks_edition() {
                continue;
            }
            if spans.len() > 2 {
                spans.push(Span::styled(" ▸ ", dim()));
            }
            let style = match i.cmp(&self.step.min(STEPS.len() - 1)) {
                std::cmp::Ordering::Less => dim(),
                std::cmp::Ordering::Equal => accent(),
                std::cmp::Ordering::Greater => dim().add_modifier(Modifier::DIM),
            };
            spans.push(Span::styled(step_label(*step), style));
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
        if let Some(status) = &self.status {
            let [_, status_row] =
                Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);
            frame.render_widget(
                Paragraph::new(Line::styled(
                    status.clone(),
                    Style::default().fg(Color::Yellow),
                )),
                status_row,
            );
        }
    }

    fn draw_settings(&mut self, frame: &mut Frame, area: Rect) {
        let width = self.fields.iter().map(|f| f.label.len()).max().unwrap_or(0);
        let mut rows: Vec<ListItem> = Vec::new();
        for (i, field) in self.fields.iter().enumerate() {
            let mut spans = vec![Span::styled(format!("{:width$}  ", field.label), dim())];
            if let Some(editing) = self.editing.as_ref().filter(|_| i == self.settings_cursor) {
                spans.push(Span::raw(format!("{}▏", editing.text())));
            } else if field.value.is_empty() {
                spans.push(Span::styled(field.hint, dim().add_modifier(Modifier::DIM)));
            } else {
                spans.push(Span::raw(field.value.clone()));
            }
            rows.push(ListItem::new(Line::from(spans)));
        }
        rows.push(ListItem::new(Line::from("continue")));
        let mut state = ListState::default();
        state.select(Some(self.settings_cursor));
        let list = List::new(rows)
            .highlight_symbol("> ")
            .highlight_style(accent());
        frame.render_stateful_widget(list, area, &mut state);
    }

    fn confirm_rows(&self) -> Vec<(String, String)> {
        let mut rows = Vec::new();
        if self.asks_edition() {
            rows.push(("edition".to_string(), edition_label(self.edition).into()));
        }
        rows.extend([
            ("flavor".to_string(), self.flavor.clone()),
            ("version".to_string(), self.version.clone()),
            ("name".to_string(), self.chosen_name()),
        ]);
        if let Some(loader) = &self.seed.loader {
            rows.push(("loader".to_string(), loader.clone()));
        }
        for field in &self.fields {
            if !field.value.is_empty() {
                rows.push((field.label.to_string(), field.value.clone()));
            }
        }
        for entry in &self.seed.extra {
            rows.push((entry.key.clone(), entry.value.clone()));
        }
        rows
    }

    fn draw_confirm(&self, frame: &mut Frame, area: Rect) {
        let rows = self.confirm_rows();
        let width = rows.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
        let mut lines: Vec<Line> = rows
            .iter()
            .map(|(key, value)| {
                Line::from(vec![
                    Span::styled(format!("{key:width$}  "), dim()),
                    Span::raw(value.clone()),
                ])
            })
            .collect();
        if self.seed.kind == EntryKind::Server {
            lines.push(Line::raw(""));
            let mark = if self.eula { "[x]" } else { "[ ]" };
            lines.push(Line::styled(
                format!("{mark} accept the Minecraft EULA ({EULA_URL})"),
                match self.eula {
                    true => Style::default().fg(Color::Green),
                    false => Style::default().fg(Color::Yellow),
                },
            ));
        }
        frame.render_widget(Paragraph::new(lines), area);
    }
}
