use sea_orm::ConnectOptions;
use std::time::Duration;

pub async fn get_sea_orm_connection(
    connection_string: &str,
) -> anyhow::Result<sea_orm::DatabaseConnection> {
    let mut retries = 5;
    while retries > 0 {
        let mut opt = ConnectOptions::new(connection_string.to_owned());
        opt.sqlx_logging(false);

        match sea_orm::Database::connect(opt).await {
            Ok(db) => return Ok(db),
            Err(e) => {
                log::warn!("Failed to connect to DB (retries left: {}): {}", retries, e);
                retries -= 1;
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
    Err(anyhow::anyhow!("Exhausted retries for DB connection"))
}
