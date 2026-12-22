use api::protocol::Route;
use client::{Client, ClientError, Context, ContextStore};
use common::pagination::{Page, Paginated};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::Target;
use crate::ui::Output;

const HOST_CONTEXT: &str = "--host";
const PAGE_SIZE: u32 = 100;

pub struct App {
    pub store: ContextStore,
    pub output: Output,
    target: Target,
}

impl App {
    pub fn new(target: Target, output: Output) -> Result<Self, ClientError> {
        Ok(Self {
            store: ContextStore::user()?,
            output,
            target,
        })
    }

    pub fn context(&self) -> Result<Context, ClientError> {
        if let Some(endpoint) = &self.target.host {
            return Ok(Context::adhoc(HOST_CONTEXT.to_owned(), endpoint.clone()));
        }
        match &self.target.context {
            Some(name) => self.store.get(name),
            None => self.store.get(&self.store.current()?),
        }
    }

    pub fn client(&self) -> Result<Client, ClientError> {
        Client::new(&self.context()?)
    }

    pub async fn list<T, R>(&self, route: impl Fn(Page) -> R) -> Result<Vec<T>, ClientError>
    where
        T: Serialize + DeserializeOwned,
        R: Route<Body = (), Response = Paginated<T>>,
    {
        let client = self.client()?;
        let mut items = Vec::new();
        let mut page = Page {
            page_size: PAGE_SIZE,
            ..Page::default()
        };
        loop {
            let found = client.send(&route(page), &()).await?;
            items.extend(found.data);
            if u64::from(page.page) >= found.pagination.total_pages {
                return Ok(items);
            }
            page.page += 1;
        }
    }
}
