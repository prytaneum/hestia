use std::future::Future;

const MAX_DEPTH: usize = 8;

tokio::task_local! {
    static CALLING: Chain;
}

/// A plugin cannot appear twice and the chain is at most [`MAX_DEPTH`] long, so extension
/// points cannot loop.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chain(Vec<String>);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ChainError {
    #[error("plugin '{0}' is already in this call chain")]
    Reentered(String),
    #[error("a call chain is at most {MAX_DEPTH} plugins deep")]
    TooDeep,
}

impl Chain {
    pub fn enter(&self, plugin: &str) -> Result<Chain, ChainError> {
        if self.0.iter().any(|held| held == plugin) {
            return Err(ChainError::Reentered(plugin.to_owned()));
        }
        if self.0.len() >= MAX_DEPTH {
            return Err(ChainError::TooDeep);
        }
        let mut next = self.0.clone();
        next.push(plugin.to_owned());
        Ok(Chain(next))
    }

    /// Runs `work` with `self` as the chain a provider call made inside it continues. The host's
    /// own code reaches providers through the engine, which knows no chain; a task that spawns
    /// its own work must scope that work again.
    pub async fn scope<F: Future>(self, work: F) -> F::Output {
        CALLING.scope(self, work).await
    }

    /// The chain [`Chain::scope`] set for the running task, or a person's (empty) outside one.
    pub fn calling() -> Chain {
        CALLING.try_with(Chain::clone).unwrap_or_default()
    }

    pub fn plugins(&self) -> &[String] {
        &self.0
    }

    pub fn caller(&self) -> Option<&str> {
        self.0.last().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_never_holds_a_plugin_twice_nor_grows_past_its_depth() {
        let mut chain = Chain::default();
        for depth in 0..MAX_DEPTH {
            chain = chain.enter(&format!("p{depth}")).unwrap();
        }
        assert_eq!(chain.caller(), Some("p7"));
        assert_eq!(chain.enter("p9"), Err(ChainError::TooDeep));
        let short = Chain::default().enter("a").unwrap().enter("b").unwrap();
        assert_eq!(short.enter("a"), Err(ChainError::Reentered("a".into())));
    }
}
