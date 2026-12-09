use diesel::define_sql_function;
use diesel::sql_types::{
    Array, BigInt, Date, Double, Integer, Interval, Nullable, Numeric, SingleValue, Text,
    Timestamptz,
};

define_sql_function!(#[aggregate] fn array_agg<T: SingleValue>(x: T) -> Array<T>);
define_sql_function! {
    /// Normalizes a crate name so that names which only differ in letter case
    /// or in `-` versus `_` compare as equal.
    ///
    /// The result is the name in lowercase with every `-` replaced by `_`, so
    /// both `Foo-Bar` and `foo_bar` become `foo_bar`. Crate names must be
    /// unique under this normalization, which the unique `index_crates_name`
    /// index on `canon_crate_name(name)` enforces.
    fn canon_crate_name(x: Text) -> Text;
}
define_sql_function!(fn canon_username(x: Text) -> Text);
define_sql_function!(fn to_char(a: Date, b: Text) -> Text);
define_sql_function!(fn lower<T: SingleValue>(x: T) -> T);
define_sql_function!(fn date_part(x: Text, y: Timestamptz) -> Double);
define_sql_function! {
    #[sql_name = "date_part"]
    fn interval_part(x: Text, y: Interval) -> Double;
}
define_sql_function!(fn floor(x: Double) -> Integer);
define_sql_function! {
    /// Rounds a PostgreSQL `numeric` to `bigint`, failing on overflow.
    #[sql_name = "int8"]
    fn to_bigint(value: Nullable<Numeric>) -> Nullable<BigInt>;
}
define_sql_function!(fn greatest<T: SingleValue>(x: T, y: T) -> T);
define_sql_function!(fn least<T: SingleValue>(x: T, y: T) -> T);
define_sql_function!(fn split_part(string: Text, delimiter: Text, n: Integer) -> Text);
define_sql_function!(fn semver_ord_v2(num: Text) -> Nullable<Bytea>);
define_sql_function! {
    /// Rebuilds the `reverse_dependencies` rows for the given dependent crate ids.
    fn rebuild_reverse_dependencies(dependent_crate_ids: Array<Integer>);
}
