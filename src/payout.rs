use bitcoincore_rpc::bitcoin::address::NetworkUnchecked;
use bitcoincore_rpc::{
    bitcoin::{Address, Amount, Network},
    Auth, Client, RpcApi,
};
use std::{env, str::FromStr};

pub struct PayoutConfig {
    pub rpc_url: String,
    pub rpc_user: String,
    pub rpc_pass: String,
    pub amount_btc: f64,
    pub payout_address: String,
    pub dry_run: bool,
}

impl PayoutConfig {
    pub fn from_env(
        amount_btc: f64,
        payout_address: String,
        dry_run: bool,
    ) -> Result<Self, String> {
        let rpc_url = env::var("BTC_RPC_URL")
            .map_err(|_| "BTC_RPC_URL environment variable is not set".to_string())?;
        let rpc_user = env::var("BTC_RPC_USER")
            .map_err(|_| "BTC_RPC_USER environment variable is not set".to_string())?;
        let rpc_pass = env::var("BTC_RPC_PASS")
            .map_err(|_| "BTC_RPC_PASS environment variable is not set".to_string())?;

        Ok(Self {
            rpc_url,
            rpc_user,
            rpc_pass,
            amount_btc,
            payout_address,
            dry_run,
        })
    }
}

pub fn send_payout(config: PayoutConfig) -> Result<String, String> {
    let address_unchecked: Address<NetworkUnchecked> = Address::from_str(&config.payout_address)
        .map_err(|err| format!("Invalid payout address: {}", err))?;
    let address = address_unchecked
        .require_network(Network::Bitcoin)
        .map_err(|err| format!("Payout address network validation failed: {}", err))?;
    let amount = Amount::from_btc(config.amount_btc)
        .map_err(|err| format!("Invalid BTC amount: {}", err))?;

    if config.dry_run {
        return Ok(format!(
            "Dry-run: would send {} BTC to {} using {}",
            amount.to_string(),
            address,
            config.rpc_url
        ));
    }

    let auth = Auth::UserPass(config.rpc_user, config.rpc_pass);
    let client = Client::new(&config.rpc_url, auth)
        .map_err(|err| format!("Failed to create RPC client: {}", err))?;

    let txid = client
        .send_to_address(&address, amount, None, None, None, None, None, None)
        .map_err(|err| format!("RPC payout failed: {}", err))?;

    Ok(txid.to_string())
}
