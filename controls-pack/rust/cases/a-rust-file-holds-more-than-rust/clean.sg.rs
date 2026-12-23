async fn orders(db: &PgPool) {
    sqlx::query_file!("queries/paid_orders.sql").fetch_all(db).await;
    println!("Select a method from the list, or update the index");
}
