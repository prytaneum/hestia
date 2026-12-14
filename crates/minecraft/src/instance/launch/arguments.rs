use super::placeholders::Placeholders;
use crate::instance::meta::Argument;
use crate::instance::rules::{Environment, allows};

pub(crate) fn render(
    arguments: &[Argument],
    environment: &Environment,
    placeholders: &Placeholders,
) -> Vec<String> {
    let mut rendered = Vec::new();
    for argument in arguments {
        match argument {
            Argument::Plain(value) => rendered.push(placeholders.substitute(value)),
            Argument::Conditional { rules, value } => {
                if allows(Some(rules), environment) {
                    rendered.extend(
                        value
                            .values()
                            .iter()
                            .map(|value| placeholders.substitute(value)),
                    );
                }
            }
        }
    }
    rendered
}
