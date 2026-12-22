cargo new --lib --quiet split
cd split
@ printf 'pub fn split_evenly(total: i64, people: i64) -> Vec<i64> {\n    vec![total / people; people as usize]\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn parts_add_up() {\n        let parts = split_evenly(100_000, 3);\n        assert_eq!(parts.iter().sum::<i64>(), 100_000, "parts were {parts:?}");\n    }\n}\n' > src/lib.rs
cat src/lib.rs
! cargo test --quiet
