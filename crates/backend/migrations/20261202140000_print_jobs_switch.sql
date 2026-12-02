-- Whether the webhook registers print jobs. Off: it answers without a code.
ALTER TABLE settings ADD COLUMN print_jobs BOOLEAN NOT NULL DEFAULT TRUE;
