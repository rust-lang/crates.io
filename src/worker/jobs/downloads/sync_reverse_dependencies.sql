WITH batch AS (
    -- Select the next batch of crates, starting after the last crate of the
    -- previous batch.
    SELECT crate_id, downloads
    FROM crate_downloads
    WHERE crate_id > $1
    ORDER BY crate_id
    LIMIT $2
), updated AS (
    -- Update the download count in all outdated rows that have one of
    -- these crates as the dependent crate.
    UPDATE reverse_dependencies
    SET dependent_downloads = batch.downloads
    FROM batch
    WHERE reverse_dependencies.dependent_crate_id = batch.crate_id
      AND reverse_dependencies.dependent_downloads IS DISTINCT FROM batch.downloads
    RETURNING 1
)
-- Return the last crate of the batch, or `NULL` if there are no crates left,
-- and the number of updated rows.
SELECT (SELECT MAX(crate_id) FROM batch) AS last_crate_id,
       (SELECT COUNT(*) FROM updated) AS count
