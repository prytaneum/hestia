use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use discord_rich_presence::activity::{Activity, Assets, Button, Timestamps};
use discord_rich_presence::error::Error;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use serde_json::Value;

use super::card::Card;

const APPLICATION: &str = "1532750283753656543";
const LOGO: &str = "hestia";
const REFRESH: Duration = Duration::from_secs(15);
const MIN_INTERVAL: Duration = Duration::from_secs(4);

pub(super) struct Discord {
    cards: Sender<Option<Card>>,
}

impl Discord {
    pub(super) fn start() -> std::io::Result<Self> {
        let (cards, received) = channel();
        std::thread::Builder::new()
            .name("discord".to_owned())
            .spawn(move || run(&received))?;
        Ok(Self { cards })
    }

    pub(super) fn show(&self, card: Option<Card>) {
        let _ = self.cards.send(card);
    }
}

fn run(cards: &Receiver<Option<Card>>) {
    let mut client = None;
    let mut shown: Option<Card> = None;
    loop {
        let next = if shown.is_some() {
            match cards.recv_timeout(REFRESH) {
                Ok(card) => card,
                Err(RecvTimeoutError::Timeout) => shown,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        } else {
            match cards.recv() {
                Ok(card) => card,
                Err(_) => return,
            }
        };
        shown = cards.try_iter().last().unwrap_or(next);
        client = match &shown {
            Some(card) => client
                .take()
                .and_then(|client| publish(client, card))
                .or_else(|| publish(connect()?, card)),
            None => None,
        };
        std::thread::sleep(MIN_INTERVAL);
    }
}

fn connect() -> Option<DiscordIpcClient> {
    let mut client = DiscordIpcClient::new(APPLICATION);
    client
        .connect()
        .inspect_err(|error| tracing::trace!(%error, "discord unavailable"))
        .ok()?;
    tracing::debug!("connected to discord");
    Some(client)
}

fn publish(mut client: DiscordIpcClient, card: &Card) -> Option<DiscordIpcClient> {
    match send(&mut client, card) {
        Ok(reply) => {
            if reply["evt"] == "ERROR" {
                tracing::warn!(message = %reply["data"]["message"], "discord refused the card");
            }
            Some(client)
        }
        Err(error) => {
            tracing::debug!(%error, "discord connection lost");
            None
        }
    }
}

fn send(client: &mut DiscordIpcClient, card: &Card) -> Result<Value, Error> {
    let mut assets = Assets::new().large_image(card.image.as_deref().unwrap_or(LOGO));
    if card.image.is_some() {
        assets = assets.small_image(LOGO).small_text("Hestia");
    }
    let mut activity = Activity::new()
        .name(card.title)
        .state(&card.state)
        .assets(assets)
        .timestamps(Timestamps::new().start(card.since));
    if let Some(details) = &card.details {
        activity = activity.details(details);
    }
    if let Some((label, url)) = &card.link {
        activity = activity.buttons(vec![Button::new(*label, url)]);
    }
    client.set_activity(activity)?;
    client.recv().map(|(_, reply)| reply)
}
