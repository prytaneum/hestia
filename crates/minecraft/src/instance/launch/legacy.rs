use super::placeholders::Placeholders;

const JVM_DEFAULTS: &[&str] = &[
    "-Djava.library.path=${natives_directory}",
    "-cp",
    "${classpath}",
];

pub(crate) fn jvm_defaults(placeholders: &Placeholders) -> Vec<String> {
    JVM_DEFAULTS
        .iter()
        .map(|argument| placeholders.substitute(argument))
        .collect()
}

pub(crate) fn game_arguments(arguments: &str, placeholders: &Placeholders) -> Vec<String> {
    arguments
        .split(' ')
        .filter(|argument| !argument.is_empty())
        .map(|argument| placeholders.substitute(argument))
        .collect()
}
