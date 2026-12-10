//! Naming rules both sides of the socket must apply identically.

use serde_json::Value;

/// A filesystem-safe slug: lowercase alphanumeric runs joined by single dashes.
/// `None` when the name has no usable characters.
pub fn slugify(name: &str) -> Option<String> {
    let mut slug = String::new();
    let mut gap = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            if gap && !slug.is_empty() {
                slug.push('-');
            }
            gap = false;
            slug.push(c.to_ascii_lowercase());
        } else {
            gap = true;
        }
    }
    (!slug.is_empty()).then_some(slug)
}

/// Whether `reference` is the entry's exact id or slugs the same as its name.
/// Unambiguous because entry names are slug-unique.
pub fn reference_matches(reference: &str, id: &str, name: &str) -> bool {
    if id == reference {
        return true;
    }
    matches!(
        (slugify(reference), slugify(name)),
        (Some(a), Some(b)) if a == b
    )
}

/// `fabric` of `fabric.fabric`. A plugin id holds no `.`, so the first one ends
/// it; core's own providers have no plugin id and are returned whole.
pub fn provider_id(id: &str) -> &str {
    id.split_once('.').map_or(id, |(_, provider)| provider)
}

pub const SERVER_PROCESS_PREFIX: &str = "server-";
pub const INSTANCE_PROCESS_PREFIX: &str = "instance-";

pub const SERVERS_PLUGIN: &str = "servers";
pub const INSTANCES_PLUGIN: &str = "instances";
pub const CONTENT_PLUGIN: &str = "content";

/// The supervisor key of a managed server's process.
pub fn server_process_id(id: &str) -> String {
    format!("{SERVER_PROCESS_PREFIX}{id}")
}

/// Case-insensitive, because NTFS resolves `SERVER-smp` to the directory of
/// `server-smp`.
pub fn is_entry_process_id(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    id.starts_with(SERVER_PROCESS_PREFIX) || id.starts_with(INSTANCE_PROCESS_PREFIX)
}

pub fn entry_of_process(id: &str) -> Option<&str> {
    if let Some(server) = id.strip_prefix(SERVER_PROCESS_PREFIX) {
        return Some(server);
    }
    let instance = id.strip_prefix(INSTANCE_PROCESS_PREFIX)?;
    Some(session_parts(id).map_or(instance, |(id, _seq)| id))
}

fn session_parts(session_id: &str) -> Option<(&str, &str)> {
    session_id
        .strip_prefix(INSTANCE_PROCESS_PREFIX)?
        .rsplit_once('_')
}

/// The instance's entry key, for in-flight sets and lifecycle guards. Not a
/// process key: each session has its own, see [`instance_session_id`].
pub fn instance_process_id(id: &str) -> String {
    format!("{INSTANCE_PROCESS_PREFIX}{id}")
}

/// The supervisor key of one launch of an instance. An id is uuid hex and never
/// contains `_`, so `instance-<id>_` is unambiguous across instances.
pub fn instance_session_id(id: &str, seq: u32) -> String {
    format!("{INSTANCE_PROCESS_PREFIX}{id}_{seq}")
}

pub fn instance_session_prefix(id: &str) -> String {
    format!("{INSTANCE_PROCESS_PREFIX}{id}_")
}

pub fn instance_id_of_session(session_id: &str) -> Option<String> {
    session_parts(session_id).map(|(id, _seq)| id.to_string())
}

/// Whether a subscription scoped to `key` covers events from `id`: an entry key
/// covers itself and its session keys. Job ids carry no `_`, so a job filter
/// matches exactly one job.
pub fn process_in_scope(key: &str, id: &str) -> bool {
    id == key
        || id
            .strip_prefix(key)
            .is_some_and(|rest| rest.starts_with('_'))
}

/// A `config.*` key segment (kebab-case, a stable CLI vocabulary) as the
/// camelCase field it serializes as: `jvm-args` to `jvmArgs`.
pub fn config_key_to_field(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    let mut upper = false;
    for c in segment.chars() {
        if c == '-' || c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// Renames every object key back to the `config.*` vocabulary, the inverse of
/// [`config_key_to_field`].
pub fn settings_to_config_keys(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| (field_to_config_key(&k), settings_to_config_keys(v)))
                .collect(),
        ),
        Value::Array(items) => {
            Value::Array(items.into_iter().map(settings_to_config_keys).collect())
        }
        other => other,
    }
}

fn field_to_config_key(field: &str) -> String {
    let mut out = String::with_capacity(field.len() + 4);
    for c in field.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// `hestia <plugin> <command>` runs a plugin, so a plugin id may not equal one of
/// these. The CLI's own test keeps the list in step with its parser.
pub const CLI_VERBS: [&str; 29] = [
    "play",
    "account",
    "auth",
    "java",
    "server",
    "instance",
    "start",
    "stop",
    "restart",
    "logs",
    "rename",
    "mod",
    "modpack",
    "resourcepack",
    "shader",
    "datapack",
    "server-plugin",
    "search",
    "sources",
    "updates",
    "job",
    "plugin",
    "cache",
    "config",
    "screenshot",
    "sync",
    "process",
    "daemon",
    "help",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_normalizes_case_and_punctuation() {
        assert_eq!(slugify("My Server!").as_deref(), Some("my-server"));
        assert_eq!(slugify("  a__b  ").as_deref(), Some("a-b"));
        assert_eq!(slugify("!!!"), None);
    }

    #[test]
    fn reference_matches_id_exact_and_slugged_name() {
        let (id, name) = ("0192f3a45b6c7d8e9f00112233445566", "My Server");
        assert!(reference_matches(id, id, name), "exact id");
        assert!(reference_matches("My Server", id, name), "exact name");
        assert!(reference_matches("my-server", id, name), "slugged name");
        assert!(reference_matches("MY  SERVER", id, name), "loose spelling");
        assert!(!reference_matches("other", id, name));
    }

    #[test]
    fn a_sessions_prefix_never_matches_a_similarly_named_instance() {
        let foo = instance_session_id("foo", 3);
        let foo_two = instance_session_id("foo-2", 1);
        assert!(foo.starts_with(&instance_session_prefix("foo")));
        assert!(!foo_two.starts_with(&instance_session_prefix("foo")));
        assert!(foo_two.starts_with(&instance_session_prefix("foo-2")));
        assert_eq!(instance_id_of_session(&foo).as_deref(), Some("foo"));
    }

    #[test]
    fn an_entry_key_scopes_its_own_sessions_only() {
        let entry = instance_process_id("foo");
        assert!(process_in_scope(&entry, &entry));
        assert!(process_in_scope(&entry, &instance_session_id("foo", 2)));
        assert!(!process_in_scope(&entry, &instance_session_id("foo-2", 1)));
        assert!(!process_in_scope(&entry, &instance_process_id("foo-2")));
        let server = server_process_id("abc");
        assert!(process_in_scope(&server, &server));
        assert!(!process_in_scope(&server, &server_process_id("abcd")));
        assert!(!process_in_scope("content-42", "content-42-7"));
    }

    #[test]
    fn config_key_translates_to_camel_field_and_back() {
        assert_eq!(config_key_to_field("jvm-args"), "jvmArgs");
        assert_eq!(config_key_to_field("memory"), "memory");
        let camel = serde_json::json!({ "defaults": { "jvmArgs": "-Xss1m", "memory": "4G" } });
        assert_eq!(
            settings_to_config_keys(camel),
            serde_json::json!({ "defaults": { "jvm-args": "-Xss1m", "memory": "4G" } })
        );
    }
}
