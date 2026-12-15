use std::collections::HashSet;

pub(crate) enum GameSupport {
    Any,
    Only(HashSet<String>),
}

impl GameSupport {
    pub(crate) fn allows(&self, game: &str) -> bool {
        match self {
            Self::Any => true,
            Self::Only(games) => games.contains(game),
        }
    }
}
