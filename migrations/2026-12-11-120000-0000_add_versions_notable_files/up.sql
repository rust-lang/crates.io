ALTER TABLE versions ADD COLUMN IF NOT EXISTS notable_files JSONB;

COMMENT ON COLUMN versions.notable_files IS 'Build script, library, binary target, README, and changelog files derived from the published package';
