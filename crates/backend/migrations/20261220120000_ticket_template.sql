-- A ticket template edited on the settings page; NULL prints with the built-in one.
ALTER TABLE settings ADD COLUMN ticket_template TEXT;
