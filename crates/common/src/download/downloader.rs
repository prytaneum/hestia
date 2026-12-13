use std::sync::Arc;

use reqwest::Client;
use tokio::{sync::Semaphore, task::JoinSet};

use super::{DownloadError, Job, Progress, report::Events, transfer};

#[derive(Debug, Clone)]
pub struct Downloader {
    http: Client,
    limit: Arc<Semaphore>,
}

impl Downloader {
    pub fn new(http: Client, concurrency: usize) -> Self {
        Self {
            http,
            limit: Arc::new(Semaphore::new(concurrency.max(1))),
        }
    }

    pub async fn fetch(&self, job: Job) -> Result<(), DownloadError> {
        let (events, _) = Events::channel();
        self.schedule(&job, &events).await
    }

    pub async fn run(
        &self,
        jobs: Vec<Job>,
        mut on_progress: impl FnMut(Progress),
    ) -> Result<(), DownloadError> {
        let mut progress = Progress::new(&jobs);
        on_progress(progress);

        let (events, mut received) = Events::channel();
        let mut tasks = JoinSet::new();
        for job in jobs {
            let downloader = self.clone();
            let events = events.clone();
            tasks.spawn(async move { downloader.schedule(&job, &events).await });
        }
        drop(events);

        loop {
            tokio::select! {
                Some(event) = received.recv() => {
                    progress.apply(event);
                    on_progress(progress);
                }
                joined = tasks.join_next() => match joined {
                    None => break,
                    Some(Ok(result)) => result?,
                    Some(Err(error)) => std::panic::resume_unwind(error.into_panic()),
                },
            }
        }

        while let Some(event) = received.recv().await {
            progress.apply(event);
            on_progress(progress);
        }
        Ok(())
    }

    async fn schedule(&self, job: &Job, events: &Events) -> Result<(), DownloadError> {
        let _permit = self
            .limit
            .acquire()
            .await
            .expect("download semaphore is never closed");
        transfer::process(&self.http, job, events).await
    }
}
