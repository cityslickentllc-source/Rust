use rust_project::config::BitcoinConfig;

#[test]
fn load_and_validate_config() {
    let config = BitcoinConfig {
        payout_address: "3FgZRS9t8HspKhrrqD9wGtPRk5fN4zxX6L".to_string(),
    };
    assert!(config.validate().is_ok());
}
