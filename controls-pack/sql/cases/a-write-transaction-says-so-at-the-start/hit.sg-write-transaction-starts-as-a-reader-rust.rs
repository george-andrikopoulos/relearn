use sqlx::SqlitePool;

async fn save(pool: &SqlitePool) -> sqlx::Result<()> {
    let tx = pool.begin().await?;
    tx.commit().await
}
