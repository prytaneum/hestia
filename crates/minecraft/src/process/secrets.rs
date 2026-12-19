use std::borrow::Cow;
use std::fmt;

const MASK: &str = "<redacted>";

#[derive(Default)]
pub struct Secrets {
    values: Vec<(String, String)>,
}

impl fmt::Debug for Secrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.values.iter().map(|(placeholder, _)| placeholder))
            .finish()
    }
}

impl Secrets {
    pub fn insert(&mut self, placeholder: impl Into<String>, value: impl Into<String>) {
        self.values.push((placeholder.into(), value.into()));
        self.values
            .sort_by_key(|(_, value)| std::cmp::Reverse(value.len()));
    }

    pub fn render(&self, argument: &str) -> String {
        self.values
            .iter()
            .fold(argument.to_owned(), |argument, (placeholder, value)| {
                argument.replace(placeholder.as_str(), value)
            })
    }

    pub fn redact<'a>(&self, line: &'a str) -> Cow<'a, str> {
        let mut line = Cow::Borrowed(line);
        for (_, secret) in &self.values {
            if !secret.is_empty() && line.contains(secret.as_str()) {
                line = Cow::Owned(line.replace(secret.as_str(), MASK));
            }
        }
        line
    }
}
