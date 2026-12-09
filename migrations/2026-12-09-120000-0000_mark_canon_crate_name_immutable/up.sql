-- `canon_crate_name()` was created without a volatility label, so it defaulted
-- to `VOLATILE`. Postgres only accepted it in index expressions because it
-- inlines the function body before checking volatility.
ALTER FUNCTION canon_crate_name(text) IMMUTABLE;
