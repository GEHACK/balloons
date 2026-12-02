CREATE TABLE printer (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  address TEXT NOT NULL DEFAULT '',
  width_dots INTEGER NOT NULL DEFAULT 576,
  auto_print BOOLEAN NOT NULL DEFAULT FALSE
);

INSERT INTO printer (id) VALUES (1);

-- A row per balloon Bode has seen while automatic printing was on, or has
-- printed. Automatic printing only prints balloons without a row.
CREATE TABLE tickets (
  balloon_id INTEGER PRIMARY KEY,
  -- Local time of the last successful print; NULL if never printed.
  printed_at TEXT,
  -- Why the last attempt failed; NULL if it didn't.
  error TEXT
);
