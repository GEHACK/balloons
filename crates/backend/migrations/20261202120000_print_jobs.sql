-- Team prints registered through the webhook. AUTOINCREMENT never reuses an
-- id, so an old cover sheet can't deliver a newer job.
CREATE TABLE print_jobs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  team_name TEXT,
  ip TEXT,
  -- Local time, "YYYY-MM-DD HH:MM:SS".
  received_at TEXT NOT NULL,
  delivered BOOLEAN NOT NULL DEFAULT FALSE
);
