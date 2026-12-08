-- The app reads both Postgres and SQLite through sqlx's Any driver, which has no JSON type: store the JSON as text.
ALTER TABLE generator_runs ALTER COLUMN output TYPE TEXT USING output::text;
