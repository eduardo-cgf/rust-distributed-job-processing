use serde::Serialize;
use serde_json::Value;
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Job {
    pub id: Uuid,
    pub task_type: String,
    pub payload: Value,
    pub status: String,
    pub created_at: i64,
}

#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn connect(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await?;

        Ok(Self { pool })
    }

    pub async fn migrate(&self) -> Result<(), sqlx::migrate::MigrateError> {
        sqlx::migrate!("./migrations").run(&self.pool).await
    }

    pub async fn create_job(&self, task_type: &str, payload: Value) -> Result<Job, sqlx::Error> {
        sqlx::query_as::<_, Job>(
            r#"
            INSERT INTO jobs (task_type, payload)
            VALUES ($1, $2)
            RETURNING id, task_type, payload, status, created_at
            "#,
        )
        .bind(task_type)
        .bind(payload)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn get_job_by_id(&self, id: Uuid) -> Result<Option<Job>, sqlx::Error> {
        sqlx::query_as::<_, Job>(
            r#"
        SELECT id, task_type, payload, status, created_at
        FROM jobs
        WHERE id = $1
        "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn list_jobs(
        &self,
        limit: i64,
        offset: i64,
        status: Option<&str>,
    ) -> Result<Vec<Job>, sqlx::Error> {
        sqlx::query_as::<_, Job>(
            r#"
        SELECT id, task_type, payload, status, created_at
        FROM jobs
        WHERE ($1::VARCHAR IS NULL OR status = $1)
        ORDER BY created_at DESC, id DESC
        LIMIT $2
        OFFSET $3
        "#,
        )
        .bind(status)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
    }
}
