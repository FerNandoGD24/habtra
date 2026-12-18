use sqlx::SqlitePool;
use chrono::{Datelike, Utc, Months};

pub struct GridData {
    pub month: u32,
    pub year: i32,
    pub habits: Vec<String>,
}

pub struct MonthlyGrids {
    pub past: GridData,
    pub current: GridData,
    pub future: GridData,
}

pub struct Backend {
    db: SqlitePool,
}

impl Backend {
    pub async fn new(db_url: &str) -> Result<Self, sqlx::Error> {
        let pool = SqlitePool::connect(db_url).await?;
        
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS habits (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                date TEXT NOT NULL
            )"
        ).execute(&pool).await?;

        Ok(Self { db: pool })
    }

    pub async fn get_grids(&self) -> MonthlyGrids {
        let now = Utc::now().date_naive();
        
        MonthlyGrids {
            past: self.get_data_for_month(now - Months::new(1)).await,
            current: self.get_data_for_month(now).await,
            future: self.get_data_for_month(now + Months::new(1)).await,
        }
    }

    async fn get_data_for_month(&self, date: chrono::NaiveDate) -> GridData {
        GridData {
            month: date.month(),
            year: date.year(),
            habits: vec!["Ejemplo".to_string()],
        }
    }

    pub async fn add_habit(&self, name: &str) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO habits (name, date) VALUES (?, ?)")
            .bind(name)
            .bind(Utc::now().to_rfc3339())
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
