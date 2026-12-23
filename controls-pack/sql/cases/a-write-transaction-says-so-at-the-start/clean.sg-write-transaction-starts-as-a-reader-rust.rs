use sqlx::SqlitePool;

async fn save(pool: &SqlitePool) -> sqlx::Result<()> {
    let tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    tx.commit().await
}
