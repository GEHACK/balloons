-- Whether tickets get a map. Off keeps the URL for later.
ALTER TABLE settings ADD COLUMN map BOOLEAN NOT NULL DEFAULT TRUE;
