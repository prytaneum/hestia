use std::path::PathBuf;

use super::variables::Variables;
use crate::game::{GameError, Processor};

pub(super) struct Step {
    jar: PathBuf,
    classpath: Vec<PathBuf>,
    args: Vec<String>,
    outputs: Vec<(PathBuf, String)>,
}

impl Step {
    pub(super) fn new(processor: &Processor, variables: &Variables) -> Result<Self, GameError> {
        Ok(Self {
            jar: variables.library(&processor.jar)?,
            classpath: processor
                .classpath
                .iter()
                .map(|name| variables.library(name))
                .collect::<Result<_, _>>()?,
            args: processor
                .args
                .iter()
                .map(|argument| variables.render(argument))
                .collect::<Result<_, _>>()?,
            outputs: processor
                .outputs
                .iter()
                .flatten()
                .map(|(path, sha1)| output(variables, path, sha1))
                .collect::<Result<_, _>>()?,
        })
    }
}

fn output(variables: &Variables, path: &str, sha1: &str) -> Result<(PathBuf, String), GameError> {
    let sha1 = variables.render(sha1)?;
    let sha1 = sha1
        .strip_prefix('\'')
        .and_then(|sha1| sha1.strip_suffix('\''))
        .unwrap_or(&sha1);
    Ok((
        PathBuf::from(variables.render(path)?),
        sha1.to_ascii_lowercase(),
    ))
}

pub(super) fn encode(steps: &[Step]) -> Result<Vec<u8>, GameError> {
    let mut plan = Plan::default();
    plan.count(steps.len())?;
    for step in steps {
        plan.text(&step.jar.to_string_lossy())?;
        plan.count(step.classpath.len())?;
        for path in &step.classpath {
            plan.text(&path.to_string_lossy())?;
        }
        plan.count(step.args.len())?;
        for argument in &step.args {
            plan.text(argument)?;
        }
        plan.count(step.outputs.len())?;
        for (path, sha1) in &step.outputs {
            plan.text(&path.to_string_lossy())?;
            plan.text(sha1)?;
        }
    }
    Ok(plan.bytes)
}

#[derive(Default)]
struct Plan {
    bytes: Vec<u8>,
}

impl Plan {
    fn count(&mut self, value: usize) -> Result<(), GameError> {
        let value = i32::try_from(value)
            .map_err(|_| GameError::Internal(format!("processor plan value {value} too large")))?;
        self.bytes.extend_from_slice(&value.to_be_bytes());
        Ok(())
    }

    fn text(&mut self, value: &str) -> Result<(), GameError> {
        self.count(value.len())?;
        self.bytes.extend_from_slice(value.as_bytes());
        Ok(())
    }
}
