
ALTER TABLE job ADD COLUMN ended_seq INTEGER NOT NULL DEFAULT 0;
ALTER TABLE job ADD COLUMN ended_n INTEGER NOT NULL DEFAULT 0;
UPDATE job SET ended_seq = (SELECT coalesce(max(seq), 0) FROM change WHERE change.at <= job.ended_at),
  ended_n = (SELECT max(other.n) FROM job AS other WHERE other.started_at <= job.ended_at)
  WHERE ended_at > 0;
