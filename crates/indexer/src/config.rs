use std::env;

/// Default number of blocks written per batch during backfill.
const DEFAULT_BACKFILL_BATCH_SIZE: usize = 500;

#[derive(Debug, Clone)]
pub struct IndexerConfig {
    pub database_url: String,
    pub rpc_url: String,
    pub start_block: u64,
    pub backfill_batch_size: usize,
}

/// Returns the trimmed value, or an error naming `key` when the variable is
/// unset, empty, or whitespace-only. An empty required value must fail at
/// load time naming the key, not later as an unrelated connection error.
fn require_non_empty(key: &str, value: Option<String>) -> Result<String, String> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(value.trim().to_owned()),
        _ => Err(format!(
            "{key} must be set and must not be empty: set {key} to a non-empty value"
        )),
    }
}

fn required_env(key: &str) -> String {
    require_non_empty(key, env::var(key).ok()).unwrap_or_else(|err| panic!("{err}"))
}

/// An optional variable set to an empty or whitespace-only value is treated
/// as unset.
fn optional_env(key: &str) -> Option<String> {
    env::var(key).ok().filter(|value| !value.trim().is_empty())
}

impl IndexerConfig {
    pub fn from_env() -> Self {
        let backfill_batch_size = optional_env("INDEXER_BACKFILL_BATCH_SIZE")
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(DEFAULT_BACKFILL_BATCH_SIZE);

        Self {
            database_url: required_env("DATABASE_URL"),
            rpc_url: required_env("RPC_URL"),
            start_block: optional_env("START_BLOCK")
                .and_then(|v| v.trim().parse::<u64>().ok())
                .unwrap_or(0),
            backfill_batch_size,
        }
    }
}

impl Default for IndexerConfig {
    fn default() -> Self {
        Self {
            database_url: String::new(),
            rpc_url: String::new(),
            start_block: 0,
            backfill_batch_size: DEFAULT_BACKFILL_BATCH_SIZE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_required_value_is_rejected_naming_the_key() {
        for value in [None, Some(String::new()), Some("   ".to_owned())] {
            let err = require_non_empty("DATABASE_URL", value).unwrap_err();
            assert!(err.contains("DATABASE_URL"), "error must name the key: {err}");
        }
    }

    #[test]
    fn non_empty_required_value_is_returned_trimmed() {
        assert_eq!(
            require_non_empty("RPC_URL", Some("  https://rpc.example  ".into())).unwrap(),
            "https://rpc.example"
        );
    }
}
