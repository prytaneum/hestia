#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Direct,
    Keybind,
    Language,
    AmbientOcclusion,
    WholeNumber,
    GraphicsFlag,
    GraphicsIndex,
    CloudsFlag,
    ToastFlag,
}

pub struct Spelling {
    pub name: &'static str,
    pub key: &'static str,
    pub since: i32,
    pub until: i32,
    pub form: Form,
}

const KEYBIND: &str = "key_";

const UNVERSIONED: i32 = 1;
const V1_16: i32 = 2566;
const V1_21_6: i32 = 4435;
const V1_21_11: i32 = 4671;
const AFTER_26_3: i32 = 5024;

const RENAMED: &[Spelling] = &[
    renamed(
        "fancyGraphics",
        "graphicsPreset",
        0,
        V1_16,
        Form::GraphicsFlag,
    ),
    renamed(
        "graphicsMode",
        "graphicsPreset",
        V1_16,
        V1_21_11,
        Form::GraphicsIndex,
    ),
    renamed(
        "graphicsPreset",
        "graphicsPreset",
        V1_21_11,
        i32::MAX,
        Form::Direct,
    ),
    renamed("clouds", "renderClouds", 0, UNVERSIONED, Form::CloudsFlag),
    renamed("renderClouds", "renderClouds", 0, i32::MAX, Form::Direct),
    renamed(
        "sound",
        "soundCategory_master",
        0,
        UNVERSIONED,
        Form::Direct,
    ),
    renamed(
        "soundCategory_master",
        "soundCategory_master",
        0,
        i32::MAX,
        Form::Direct,
    ),
    renamed("music", "soundCategory_music", 0, UNVERSIONED, Form::Direct),
    renamed(
        "soundCategory_music",
        "soundCategory_music",
        0,
        i32::MAX,
        Form::Direct,
    ),
    renamed("showCape", "modelPart_cape", 0, UNVERSIONED, Form::Direct),
    renamed(
        "modelPart_cape",
        "modelPart_cape",
        0,
        i32::MAX,
        Form::Direct,
    ),
    renamed(
        "showNowPlayingToast",
        "musicToast",
        V1_21_6,
        V1_21_11,
        Form::ToastFlag,
    ),
    renamed("musicToast", "musicToast", V1_21_11, i32::MAX, Form::Direct),
    renamed(
        "key_key.swapHands",
        "key_key.swapOffhand",
        0,
        V1_16,
        Form::Keybind,
    ),
    renamed(
        "key_key.swapOffhand",
        "key_key.swapOffhand",
        V1_16,
        i32::MAX,
        Form::Keybind,
    ),
    renamed(
        "key_key.socialInteractions",
        "key_key.socialInteractions",
        0,
        AFTER_26_3,
        Form::Keybind,
    ),
    renamed(
        "key_key.otherPlayers",
        "key_key.socialInteractions",
        AFTER_26_3,
        i32::MAX,
        Form::Keybind,
    ),
];

const fn renamed(
    name: &'static str,
    key: &'static str,
    since: i32,
    until: i32,
    form: Form,
) -> Spelling {
    Spelling {
        name,
        key,
        since,
        until,
        form,
    }
}

pub fn of_name(name: &str) -> (&str, Form) {
    RENAMED
        .iter()
        .find(|spelling| spelling.name == name)
        .map_or_else(
            || (name, plain_form(name)),
            |spelling| (spelling.key, spelling.form),
        )
}

pub fn for_version(key: &str, version: i32) -> Vec<(&str, Form)> {
    if !RENAMED.iter().any(|spelling| spelling.key == key) {
        return vec![(key, plain_form(key))];
    }
    RENAMED
        .iter()
        .filter(|spelling| {
            spelling.key == key && (spelling.since..spelling.until).contains(&version)
        })
        .map(|spelling| (spelling.name, spelling.form))
        .collect()
}

fn plain_form(name: &str) -> Form {
    match name {
        "ao" => Form::AmbientOcclusion,
        "lang" => Form::Language,
        "menuBackgroundBlurriness" => Form::WholeNumber,
        _ if name.starts_with(KEYBIND) => Form::Keybind,
        _ => Form::Direct,
    }
}
