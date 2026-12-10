#![no_main]

use hestia::badge::{self, Badge};
use hestia::notify::Level;
use hestia::{data, jobs, messages, notify, progress, secrets, settings};
use hestia::{Commands, Error, Lifecycle, OnJobDone, OnSchedule, SettingsChanged, UiRequests};

struct Tour;

fn expect(ok: bool, what: &str) -> Result<(), Error> {
    match ok {
        true => Ok(()),
        false => Err(Error::Other(what.to_owned())),
    }
}

fn tour() -> Result<(), Error> {
    std::fs::write("/data/note.txt", "kept").map_err(|e| Error::Other(e.to_string()))?;

    settings::set("volume", "7")?;
    expect(settings::get("volume")?.as_deref() == Some("7"), "setting")?;
    expect(
        matches!(settings::set("bad", "{"), Err(Error::Invalid(_))),
        "setting must be JSON",
    )?;

    let args = [("name".to_owned(), "Ann".to_owned())];
    expect(
        messages::text("greeting", &args) == "Hello Ann",
        "catalogue text",
    )?;
    expect(messages::text("absent", &[]) == "absent", "key fallback")?;

    for line in 0..5 {
        notify::notify(Level::Info, &format!("notice {line}"))?;
    }
    expect(
        matches!(
            notify::notify(Level::Info, "one too many"),
            Err(Error::Busy)
        ),
        "notice budget",
    )?;
    let mut reached = 0;
    while matches!(badge::set_badge("page", None), Err(Error::Unsupported)) {
        reached += 1;
    }
    expect(
        (1..=5).contains(&reached) && matches!(badge::set_badge("page", None), Err(Error::Busy)),
        "badges spend the notice budget",
    )?;

    for bad in [
        "http://example.com/",
        "https://1.2.3.4/",
        "https://user:pw@example.com/",
        "nonsense",
    ] {
        expect(matches!(notify::open_url(bad), Err(Error::Invalid(_))), bad)?;
    }
    notify::open_url("https://example.com/docs")?;
    expect(
        matches!(
            notify::open_url("https://example.com/again"),
            Err(Error::Busy)
        ),
        "url budget",
    )?;

    expect(!progress::cancelled(), "not cancelled")?;
    expect(
        matches!(notify::confirm("sure?"), Err(Error::Unsupported)),
        "confirm needs a person",
    )
}

fn secret() -> Result<(), Error> {
    secrets::set("token", "s3cret")?;
    expect(
        secrets::get("token")?.as_deref() == Some("s3cret"),
        "secret",
    )
}

fn hold() -> Result<(), Error> {
    expect(data::try_lock("x")?, "first lock")?;
    notify::notify(Level::Info, "locked")?;
    let mut spins = 0u64;
    loop {
        spins = std::hint::black_box(spins.wrapping_add(1));
    }
}

impl Lifecycle for Tour {
    fn init() -> Result<(), Error> {
        let mode = std::fs::read_to_string("/data/mode").unwrap_or_default();
        match mode.trim() {
            "tour" => tour(),
            "secret" => secret(),
            "hold" => hold(),
            "contend" => expect(!data::try_lock("x")?, "lock is held"),
            "free" => expect(data::try_lock("x")?, "lock was released"),
            other => Err(Error::Invalid(other.to_owned())),
        }
    }
}

impl SettingsChanged for Tour {
    fn changed(key: String, value: String) -> Result<(), Error> {
        if !notify::confirm(&format!("apply {key}?"))? {
            return Err(Error::Failed("declined".into()));
        }
        std::fs::write("/data/changed", format!("{key}={value}"))
            .map_err(|e| Error::Other(e.to_string()))
    }
}

fn note(file: &str, text: &str) -> Result<(), Error> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("/data/{file}"))
        .map_err(|e| Error::Other(e.to_string()))?;
    writeln!(file, "{text}").map_err(|e| Error::Other(e.to_string()))
}

impl Commands for Tour {
    fn run(command: String, args: String) -> Result<(), Error> {
        match command.as_str() {
            "echo" => note("ran", &format!("{command} {args}")),
            "ask" => {
                notify::notify(Level::Info, "asking")?;
                notify::open_url("https://example.com/docs")?;
                match notify::confirm("proceed?")? {
                    true => note("ran", "confirmed"),
                    false => Err(Error::Failed("declined".into())),
                }
            }
            "work" => {
                for step in 0..3 {
                    progress::report(step, 3, "working");
                    if progress::cancelled() {
                        return Err(Error::Failed("cancelled".into()));
                    }
                }
                note("ran", "worked")
            }
            "wait" => {
                notify::notify(Level::Info, "waiting")?;
                loop {
                    std::hint::spin_loop();
                }
            }
            "say" => {
                let said: Vec<String> = ["greeting", "only-default", "absent"]
                    .iter()
                    .map(|key| messages::text(key, &[]))
                    .collect();
                note("said", &said.join("|"))
            }
            "badge" => {
                let invalid = || Error::Invalid(args.clone());
                let (page, shown) = args
                    .split('"')
                    .nth(3)
                    .and_then(|set| set.split_once(' '))
                    .ok_or_else(invalid)?;
                let badge = match shown {
                    "none" => None,
                    "dot" => Some(Badge::Dot),
                    count => Some(Badge::Count(count.parse().map_err(|_| invalid())?)),
                };
                badge::set_badge(page, badge)
            }
            "trap" => panic!("trapped on purpose"),
            "spawn" => note("spawned", &jobs::start("echo", "{}")?),
            "flood" => {
                let mut started = 0;
                while jobs::start("echo", "{}").is_ok() {
                    started += 1;
                }
                note("flood", &started.to_string())
            }
            other => Err(Error::NotFound(other.to_owned())),
        }
    }
}

impl OnSchedule for Tour {
    fn tick(schedule: String) -> Result<(), Error> {
        note("ticks", &schedule)?;
        note("greeted", &messages::text("greeting", &[]))
    }
}

impl OnJobDone for Tour {
    fn finished(job: String, outcome: hestia::JobOutcome) -> Result<(), Error> {
        note("done", &format!("{job} {outcome:?}"))?;
        notify::notify(Level::Info, "job ended")
    }
}

impl UiRequests for Tour {
    fn request(entry: Option<String>, name: String, args: String) -> Result<String, Error> {
        match name.as_str() {
            "fail" => Err(Error::Invalid(args)),
            _ => Ok(format!("{}|{name}|{args}", entry.unwrap_or_default())),
        }
    }
}

hestia::export!(Tour);
