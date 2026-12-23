async fn orders(db: &PgPool) {
    sqlx::query("SELECT id, total FROM orders WHERE paid").fetch_all(db).await; //~ sql-in-rust
    let sql = r#"
        INSERT INTO audit (who) VALUES ($1)"#; //^ sql-in-rust
}
