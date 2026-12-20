const SELECTED: &str = "resourcePacks";
const ACCEPTED_INCOMPATIBLE: &str = "incompatibleResourcePacks";
const VERSION: &str = "version";
const PREFIX: &str = "file/";
const PREFIXED_NAMES: i32 = 1444;

pub struct PackSelection {
    prefix: &'static str,
    selected: Vec<String>,
    accepted: Vec<String>,
}

impl PackSelection {
    pub fn parse(options: &str) -> Self {
        let value = |name: &str| {
            options
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(key, _)| *key == name)
                .map(|(_, raw)| raw)
        };
        let list = |name: &str| {
            value(name)
                .and_then(|raw| serde_json::from_str(raw).ok())
                .unwrap_or_default()
        };
        let version = value(VERSION)
            .and_then(|raw| raw.trim().parse::<i32>().ok())
            .unwrap_or_default();
        Self {
            prefix: if version >= PREFIXED_NAMES {
                PREFIX
            } else {
                ""
            },
            selected: list(SELECTED),
            accepted: list(ACCEPTED_INCOMPATIBLE),
        }
    }

    pub fn contains(&self, file_name: &str) -> bool {
        self.selected.contains(&self.id(file_name))
    }

    pub fn set(&mut self, file_name: &str, selected: bool) {
        let id = self.id(file_name);
        if self.selected.contains(&id) == selected {
            return;
        }
        self.accepted.retain(|known| *known != id);
        if selected {
            self.accepted.push(id.clone());
            self.selected.push(id);
        } else {
            self.selected.retain(|known| *known != id);
        }
    }

    pub fn write(&self, options: &str) -> serde_json::Result<String> {
        let newline = if options.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let mut written: String = options
            .lines()
            .filter(|line| {
                !line
                    .split_once(':')
                    .is_some_and(|(key, _)| key == SELECTED || key == ACCEPTED_INCOMPATIBLE)
            })
            .flat_map(|line| [line, newline])
            .collect();
        for (name, list) in [
            (SELECTED, &self.selected),
            (ACCEPTED_INCOMPATIBLE, &self.accepted),
        ] {
            written.push_str(name);
            written.push(':');
            written.push_str(&serde_json::to_string(list)?);
            written.push_str(newline);
        }
        Ok(written)
    }

    fn id(&self, file_name: &str) -> String {
        format!("{}{file_name}", self.prefix)
    }
}
