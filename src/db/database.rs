use anyhow::Result;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};

pub struct Database {
    pub(crate) pool: SqlitePool,
}

impl Database {
    pub async fn open(database_url: &str) -> Result<Self> {
        let options = SqliteConnectOptions::new()
            .filename(database_url)
            .create_if_missing(true)
            .foreign_keys(true);

        let pool = SqlitePool::connect_with(options).await?;

        sqlx::migrate!("./migrations").run(&pool).await?;

        Ok(Self{ pool })
    }

    pub async fn open_test() -> Result<Self> {
        let options = SqliteConnectOptions::new()
            .filename(":memory:")
            .create_if_missing(true)
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new().max_connections(1).connect_with(options).await?;

        sqlx::migrate!("./migrations").run(&pool).await?;

        Ok(Self{ pool })
    }
}

#[cfg(test)]
mod tests {
    use super::Database;

    #[tokio::test]
    async fn test_database_open() {
        let db = Database::open(":memory:").await;
        assert!(db.is_ok(), "Database failed to open");
    }

    #[tokio::test]
    #[ignore]
    async fn test_database_open_test() {
        let db = Database::open_test().await;
        assert!(db.is_ok(), "Database failed to open");
    }
}
