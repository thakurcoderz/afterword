use serde::Serialize;
use serde_json::Value;
use sqlx::{AnyPool, FromRow};

use crate::support::Result;

/// The latest output of one generator for one meeting; also the "has this already run" record.
#[derive(Debug, Clone, Serialize)]
pub struct GeneratorRun {
    pub id: i64,
    pub meeting_id: String,
    pub generator: String,
    pub model: String,
    pub transcript_sha256: String,
    pub output: Value,
}

/// As stored: the Any driver has no JSON type, so `output` is JSON text in both Postgres and SQLite.
#[derive(FromRow)]
struct Row {
    id: i64,
    meeting_id: String,
    generator: String,
    model: String,
    transcript_sha256: String,
    output: String,
}

impl TryFrom<Row> for GeneratorRun {
    type Error = crate::support::Error;

    fn try_from(row: Row) -> Result<Self> {
        Ok(GeneratorRun {
            id: row.id,
            meeting_id: row.meeting_id,
            generator: row.generator,
            model: row.model,
            transcript_sha256: row.transcript_sha256,
            output: serde_json::from_str(&row.output)?,
        })
    }
}

impl GeneratorRun {
    pub async fn find(db: &AnyPool, meeting_id: &str, generator: &str) -> Result<Option<GeneratorRun>> {
        let sql = "SELECT id, meeting_id, generator, model, transcript_sha256, output FROM generator_runs WHERE meeting_id = $1 AND generator = $2";
        let row: Option<Row> = sqlx::query_as(sql)
            .bind(meeting_id)
            .bind(generator)
            .fetch_optional(db)
            .await?;
        row.map(GeneratorRun::try_from).transpose()
    }

    pub async fn for_meeting(db: &AnyPool, meeting_id: &str) -> Result<Vec<GeneratorRun>> {
        let sql = "SELECT id, meeting_id, generator, model, transcript_sha256, output FROM generator_runs WHERE meeting_id = $1 ORDER BY generator, id";
        let rows: Vec<Row> = sqlx::query_as(sql).bind(meeting_id).fetch_all(db).await?;
        rows.into_iter().map(GeneratorRun::try_from).collect()
    }

    pub async fn all(db: &AnyPool) -> Result<Vec<GeneratorRun>> {
        let sql = "SELECT id, meeting_id, generator, model, transcript_sha256, output FROM generator_runs ORDER BY meeting_id, generator, id";
        let rows: Vec<Row> = sqlx::query_as(sql).fetch_all(db).await?;
        rows.into_iter().map(GeneratorRun::try_from).collect()
    }

    pub async fn save(
        db: &AnyPool,
        meeting_id: &str,
        generator: &str,
        model: &str,
        transcript_sha256: &str,
        output: &Value,
    ) -> Result<GeneratorRun> {
        // Plain SQL both Postgres and SQLite (3.35+, for RETURNING) accept.
        let sql = "INSERT INTO generator_runs (meeting_id, generator, model, transcript_sha256, output)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (meeting_id, generator) DO UPDATE
             SET model = EXCLUDED.model, transcript_sha256 = EXCLUDED.transcript_sha256,
                 output = EXCLUDED.output, created_at = CURRENT_TIMESTAMP
             RETURNING id, meeting_id, generator, model, transcript_sha256, output";
        let row: Row = sqlx::query_as(sql)
            .bind(meeting_id)
            .bind(generator)
            .bind(model)
            .bind(transcript_sha256)
            .bind(output.to_string())
            .fetch_one(db)
            .await?;
        row.try_into()
    }
}
