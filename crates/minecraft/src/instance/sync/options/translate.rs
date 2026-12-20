use super::keys;
use super::spelling::{self, Form};

const LOWERCASE_LANGUAGES: i32 = 816;
const NAMED_KEYS: i32 = 1445;
const JSON_VALUES: i32 = 3105;
const BOOLEAN_AMBIENT_OCCLUSION: i32 = 3218;

const QUOTED: &[&str] = &[
    "graphicsPreset",
    "inactivityFpsLimit",
    "mainHand",
    "musicFrequency",
    "musicToast",
    "preferredGraphicsBackend",
    "renderClouds",
    "sharePresence",
];

#[derive(Clone, Copy)]
struct Style {
    quoted: bool,
    numeric: bool,
    uppercase_region: bool,
}

pub fn read(name: &str, raw: &str) -> Option<(String, String)> {
    let (key, form) = spelling::of_name(name);
    let raw = unquoted(raw);
    let value = match (form, raw) {
        (Form::Keybind, _) => read_bind(raw),
        (Form::Language, _) => raw.to_lowercase(),
        (Form::WholeNumber, _) => raw.strip_suffix(".0").unwrap_or(raw).to_owned(),
        (Form::AmbientOcclusion, "0") => "false".to_owned(),
        (Form::AmbientOcclusion, "1" | "2") | (Form::CloudsFlag, "true") => "true".to_owned(),
        (Form::GraphicsFlag, "false") | (Form::GraphicsIndex, "0") => "fast".to_owned(),
        (Form::GraphicsFlag, "true") | (Form::GraphicsIndex, "1") => "fancy".to_owned(),
        (Form::GraphicsIndex, "2") => "fabulous".to_owned(),
        (Form::CloudsFlag, "false") => "false".to_owned(),
        (Form::ToastFlag, "true") => "pause_and_toast".to_owned(),
        (Form::ToastFlag, "false") => "never".to_owned(),
        (Form::Direct | Form::AmbientOcclusion, _) => raw.to_owned(),
        _ => return None,
    };
    Some((key.to_owned(), value))
}

pub fn rewrite(name: &str, raw: &str, value: &str) -> Option<String> {
    let bare = unquoted(raw);
    encode(
        spelling::of_name(name).1,
        value,
        Style {
            quoted: raw.starts_with('"'),
            numeric: split_modifier(bare).0.parse::<i32>().is_ok(),
            uppercase_region: bare.contains(char::is_uppercase),
        },
    )
}

pub fn spell(key: &str, value: &str, version: i32) -> Vec<(String, String)> {
    spelling::for_version(key, version)
        .into_iter()
        .filter_map(|(name, form)| {
            let numeric = match form {
                Form::AmbientOcclusion => version < BOOLEAN_AMBIENT_OCCLUSION,
                _ => version < NAMED_KEYS,
            };
            let style = Style {
                quoted: version >= JSON_VALUES && QUOTED.contains(&name),
                numeric,
                uppercase_region: version < LOWERCASE_LANGUAGES,
            };
            Some((name.to_owned(), encode(form, value, style)?))
        })
        .collect()
}

fn encode(form: Form, value: &str, style: Style) -> Option<String> {
    let raw = match (form, value) {
        (Form::Keybind, _) if style.numeric => {
            let (bind, modifier) = split_modifier(value);
            format!("{}{modifier}", keys::code(bind)?)
        }
        (Form::Language, _) if style.uppercase_region => uppercase_region(value),
        (Form::AmbientOcclusion, "true") if style.numeric => "2".to_owned(),
        (Form::AmbientOcclusion, "false") if style.numeric => "0".to_owned(),
        (Form::GraphicsFlag, "fast") | (Form::CloudsFlag, "false") | (Form::ToastFlag, "never") => {
            "false".to_owned()
        }
        (Form::GraphicsFlag, "fancy" | "fabulous")
        | (Form::CloudsFlag, "true" | "fast")
        | (Form::ToastFlag, "pause" | "pause_and_toast") => "true".to_owned(),
        (Form::GraphicsIndex, "fast") => "0".to_owned(),
        (Form::GraphicsIndex, "fancy") => "1".to_owned(),
        (Form::GraphicsIndex, "fabulous") => "2".to_owned(),
        (
            Form::Direct
            | Form::Keybind
            | Form::Language
            | Form::WholeNumber
            | Form::AmbientOcclusion,
            _,
        ) => value.to_owned(),
        _ => return None,
    };
    Some(if style.quoted {
        format!("\"{raw}\"")
    } else {
        raw
    })
}

fn unquoted(raw: &str) -> &str {
    raw.strip_prefix('"')
        .and_then(|raw| raw.strip_suffix('"'))
        .unwrap_or(raw)
}

fn read_bind(raw: &str) -> String {
    let (bind, modifier) = split_modifier(raw);
    bind.parse()
        .ok()
        .and_then(keys::name)
        .map_or_else(|| raw.to_owned(), |name| format!("{name}{modifier}"))
}

fn split_modifier(bind: &str) -> (&str, &str) {
    bind.split_at(bind.find(':').unwrap_or(bind.len()))
}

fn uppercase_region(language: &str) -> String {
    match language.split_once('_') {
        Some((code, region)) => format!("{code}_{}", region.to_uppercase()),
        None => language.to_owned(),
    }
}
