use axum::Router;

pub fn routes() -> Router {
    Router::new()
}

pub async fn count(db: &sqlx::PgPool) -> i64 {
    0
}
