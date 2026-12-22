use axum::Router;

use super::Routes;
use crate::handlers;
use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    let mut routes = Routes::default();
    handlers::system::register(&mut routes);
    handlers::pairing::register(&mut routes);
    handlers::clients::register(&mut routes);
    handlers::servers::register(&mut routes);
    routes.into_router(state)
}
