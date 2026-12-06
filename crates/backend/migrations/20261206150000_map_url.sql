-- Maps come from any URL with placeholders now, not from loom's base URL, and
-- none by default. The time zone comes from the environment (TZ).
ALTER TABLE settings RENAME COLUMN loom_url TO map_url;
UPDATE settings SET map_url = '';
ALTER TABLE settings DROP COLUMN timezone;
