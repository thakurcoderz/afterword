use serde::Serialize;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};

use crate::support::Result;

/// The latest output of one generator for one meeting; also the "has this already run" record.
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct GeneratorRun {
    pub id: i64,
    pub meeting_id: String,
    pub generator: String,
    pub model: String,
    pub transcript_sha256: String,
    pub output: Json<Value>,
}

impl GeneratorRun {
    pub async fn find(db: &PgPool, meeting_id: &str, generator: &str) -> Result<Option<GeneratorRun>> {
        let sql = "SELECT id, meeting_id, generator, model, transcript_sha256, output FROM generator_runs WHERE meeting_id = $1 AND generator = $2";
        Ok(sqlx::query_as(sql)
            .bind(meeting_id)
            .bind(generator)
            .fetch_optional(db)
            .await?)
    }

    pub async fn for_meeting(db: &PgPool, meeting_id: &str) -> Result<Vec<GeneratorRun>> {
        let sql = "SELECT id, meeting_id, generator, model, transcript_sha256, output FROM generator_runs WHERE meeting_id = $1 ORDER BY generator, id";
        Ok(sqlx::query_as(sql).bind(meeting_id).fetch_all(db).await?)
    }

    pub async fn all(db: &PgPool) -> Result<Vec<GeneratorRun>> {
        let sql = "SELECT id, meeting_id, generator, model, transcript_sha256, output FROM generator_runs ORDER BY meeting_id, generator, id";
        Ok(sqlx::query_as(sql).fetch_all(db).await?)
    }

    pub async fn save(
        db: &PgPool,
        meeting_id: &str,
        generator: &str,
        model: &str,
        transcript_sha256: &str,
        output: &Value,
    ) -> Result<GeneratorRun> {
        let sql = "INSERT INTO generator_runs (meeting_id, generator, model, transcript_sha256, output)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (meeting_id, generator) DO UPDATE
             SET model = EXCLUDED.model, transcript_sha256 = EXCLUDED.transcript_sha256,
                 output = EXCLUDED.output, created_at = now()
             RETURNING id, meeting_id, generator, model, transcript_sha256, output";
        Ok(sqlx::query_as(sql)
            .bind(meeting_id)
            .bind(generator)
            .bind(model)
            .bind(transcript_sha256)
            .bind(Json(output))
            .fetch_one(db)
            .await?)
    }
}
