-- safety-assured:start
-- The column is no longer read or written. It was replaced by
-- `versions.notable_files`.
ALTER TABLE versions DROP COLUMN target_metadata;
-- safety-assured:end
