-- Submit time of the ticket's balloon, in unix seconds. DOMjudge reuses balloon
-- ids after a reset: the same id with another time is another contest's balloon.
-- NULL until the next refresh fills it in.
ALTER TABLE tickets ADD COLUMN submitted_at REAL;
