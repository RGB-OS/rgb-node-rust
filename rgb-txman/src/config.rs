use rgb_lib::keys::Keys;
use rgb_lib::{generate_keys, restore_keys, BitcoinNetwork};
use serde::{Deserialize, Serialize};
use serde_valid::toml::FromTomlStr;

// {
//     "bitcoind_rpc_username": "__cookie__",
//     "bitcoind_rpc_password": "f96175e5144f5c14efd2a6c5777a015182bda82a79ebdf8502826f15184c7362",
//     "bitcoind_rpc_host": "3.19.154.196",
//     "bitcoind_rpc_port": 8332,
//     "indexer_url": "ssl://electrum.iriswallet.com:50003",
//     "proxy_endpoint": "rpcs://proxy.iriswallet.com/0.2/json-rpc"
// }

// const ELECTRUM_URL: &str = "ssl://electrum.blockstream.info:60002";
// const PROXY_URL: &str = "https://proxy.rgbtools.org";

#[derive(Serialize, Deserialize, Default, Clone, Debug, serde_valid::Validate)]
pub struct Config {
    pub alias: String,
    pub data_dir: String,
    pub network: String,
    pub mnemonic: Option<String>,
    pub btc_rpc_address: String,
    pub btc_rpc_user: String,
    pub btc_rpc_password: String,
    pub indexer_address: String,
    pub proxy_address: Vec<String>,

    /// Master xPub
    pub xpub: String,
    /// Account-level xPub of the vanilla-side of the wallet
    pub account_xpub_vanilla: String,
    /// Account-level xPub of the colored-side of the wallet
    pub account_xpub_colored: String,
    /// Fingerprint of the master xPub
    pub master_fingerprint: String,
}

impl Config {
    pub fn net(&self) -> BitcoinNetwork {
        match self.network.to_ascii_lowercase().as_str() {
            "mainnet" => BitcoinNetwork::Mainnet,
            "regtest" => BitcoinNetwork::Regtest,
            "signet" => BitcoinNetwork::Signet,
            "testnet" => BitcoinNetwork::Testnet,
            "testnet4" => BitcoinNetwork::Testnet4,
            _ => BitcoinNetwork::Mainnet,
        }
    }

    pub fn read(path: &str) -> anyhow::Result<Config> {
        let contents = std::fs::read_to_string(path)?;
        let config: Config = Config::from_toml_str(&contents)?;

        Ok(config)
    }

    pub fn get_keys(&self, generate_new: bool) -> anyhow::Result<Keys> {
        if let Some(mnemonic) = self.mnemonic.as_ref() {
            return Ok(restore_keys(self.net(), mnemonic.to_owned())?);
        }

        if generate_new {
            return Ok(generate_keys(self.net()));
        }

        Ok(Keys {
            mnemonic: Default::default(),
            xpub: Default::default(),
            master_fingerprint: self.master_fingerprint.clone(),
            account_xpub_colored: self.account_xpub_colored.clone(),
            account_xpub_vanilla: self.account_xpub_vanilla.clone(),
        })
    }
}
