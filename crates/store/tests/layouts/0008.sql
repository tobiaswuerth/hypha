
ALTER TABLE job ADD COLUMN started_seq INTEGER NOT NULL DEFAULT 0;
UPDATE job SET started_seq = (SELECT coalesce(max(seq), 0) FROM change WHERE change.at < job.started_at);
