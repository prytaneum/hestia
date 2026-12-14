use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};

use crate::instance::{LogLevel, LogLine, LogStream};

const EVENT_START: &str = "<log4j:Event";
const EVENT_END: &str = "</log4j:Event>";

pub(super) struct Log4jParser {
    stream: LogStream,
    pending: Option<String>,
}

#[derive(Default)]
struct Parsed {
    level: Option<LogLevel>,
    time: Option<i64>,
    thread: Option<String>,
    message: String,
    throwable: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    None,
    Message,
    Throwable,
}

impl Log4jParser {
    pub(super) fn new(stream: LogStream) -> Self {
        Self {
            stream,
            pending: None,
        }
    }

    pub(super) fn push(&mut self, line: String) -> Vec<LogLine> {
        if let Some(pending) = &mut self.pending {
            pending.push('\n');
            pending.push_str(&line);
            if line.contains(EVENT_END) {
                let event = self.pending.take().unwrap_or_default();
                return self.parse(&event);
            }
            return Vec::new();
        }
        if line.trim().is_empty() {
            return Vec::new();
        }
        if line.trim_start().starts_with(EVENT_START) {
            if line.contains(EVENT_END) {
                return self.parse(&line);
            }
            self.pending = Some(line);
            return Vec::new();
        }
        vec![self.plain(line)]
    }

    pub(super) fn finish(&mut self) -> Vec<LogLine> {
        self.pending
            .take()
            .map(|pending| {
                pending
                    .lines()
                    .map(|line| self.plain(line.to_owned()))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn parse(&self, event: &str) -> Vec<LogLine> {
        match parse_event(event) {
            Some(parsed) => self.lines(parsed),
            None => event
                .lines()
                .map(|line| self.plain(line.to_owned()))
                .collect(),
        }
    }

    fn lines(&self, parsed: Parsed) -> Vec<LogLine> {
        let text = if parsed.throwable.is_empty() {
            parsed.message
        } else {
            format!("{}\n{}", parsed.message, parsed.throwable)
        };
        text.trim_end_matches(['\n', '\r'])
            .split('\n')
            .map(|line| LogLine {
                stream: self.stream,
                level: parsed.level,
                time: parsed.time,
                thread: parsed.thread.clone(),
                message: line.trim_end_matches('\r').to_owned(),
            })
            .collect()
    }

    fn plain(&self, message: String) -> LogLine {
        LogLine {
            stream: self.stream,
            level: None,
            time: None,
            thread: None,
            message,
        }
    }
}

fn parse_event(event: &str) -> Option<Parsed> {
    let mut reader = Reader::from_str(event);
    let mut parsed = Parsed::default();
    let mut section = Section::None;
    loop {
        match reader.read_event().ok()? {
            Event::Start(start) | Event::Empty(start) => match start.name().as_ref() {
                "log4j:Event" => {
                    for attribute in start.attributes().flatten() {
                        let value = attribute
                            .normalized_value(XmlVersion::Implicit1_0)
                            .ok()?
                            .into_owned();
                        match attribute.key.as_ref() {
                            "level" => parsed.level = value.parse().ok(),
                            "timestamp" => parsed.time = value.parse().ok(),
                            "thread" => parsed.thread = Some(value),
                            _ => {}
                        }
                    }
                }
                "log4j:Message" => section = Section::Message,
                "log4j:Throwable" => section = Section::Throwable,
                _ => {}
            },
            Event::End(end) => {
                if matches!(end.name().as_ref(), "log4j:Message" | "log4j:Throwable") {
                    section = Section::None;
                }
            }
            Event::CData(data) => append(&mut parsed, section, &data.into_inner()),
            Event::Text(text) => append(&mut parsed, section, &text.xml10_content()),
            Event::GeneralRef(reference) => {
                let resolved = match reference.resolve_char_ref().ok()? {
                    Some(character) => character.to_string(),
                    None => resolve_predefined_entity(&reference)?.to_owned(),
                };
                append(&mut parsed, section, &resolved);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Some(parsed)
}

fn append(parsed: &mut Parsed, section: Section, text: &str) {
    match section {
        Section::Message => parsed.message.push_str(text),
        Section::Throwable => parsed.throwable.push_str(text),
        Section::None => {}
    }
}
