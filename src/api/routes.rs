use axum::Router;
use axum::routing::get;

use super::handlers::get_triad_positions;

pub fn router() -> Router {
    Router::new().route("/api/triad", get(get_triad_positions))
}
