/*
** src/macros.rs
*/

#[macro_export]
macro_rules! hash_map {
    ($($k: expr => $v:expr),* $(,)?) => {
        std::collections::HashMap::from([$(($k, $v),)*])
    };
}
