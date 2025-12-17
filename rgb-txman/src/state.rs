use std::collections::HashMap;
use std::path::Path;

use rgb_lib::wallet::{
    Balance, BtcBalance, DatabaseType, Online, OperationResult, ReceiveData, Recipient, Wallet,
    WalletData,
};
use rgb_lib::AssetSchema;

use super::Config;

pub struct RgbWalletState {
    pub id: String,
    pub wallet: rgb_lib::Wallet,
    pub wallet_online: Online,

    ro: bool,
    proxy_host: Vec<String>,
}

impl RgbWalletState {
    pub fn new_ro_wallet(
        config: &Config,
        xpub_colored: String,
        xpub_vanilla: String,
        master_fingerprint: String,
        max_allocations_per_utxo: Option<u32>,
    ) -> Result<Self, rgb_lib::Error> {
        let data_dir = Path::new(&config.data_dir).join(&config.alias);

        std::fs::create_dir_all(&data_dir)?;

        let mut wallet = Wallet::new(WalletData {
            data_dir: data_dir.to_str().unwrap().to_owned(),
            bitcoin_network: config.net(),
            database_type: DatabaseType::Sqlite,
            max_allocations_per_utxo: max_allocations_per_utxo.unwrap_or(5),
            account_xpub_colored: xpub_colored,
            account_xpub_vanilla: xpub_vanilla,
            mnemonic: None,
            master_fingerprint: master_fingerprint.clone(),
            vanilla_keychain: None,
            supported_schemas: vec![AssetSchema::Nia],
        })?;

        let online = wallet.go_online(false, config.indexer_address.clone())?;

        Ok(RgbWalletState {
            ro: true,
            id: master_fingerprint,
            wallet,
            wallet_online: online,
            proxy_host: config.proxy_address.clone(),
        })
    }
    pub fn new_wallet(
        config: &Config,
        generate_new_kp: bool,
        max_allocations_per_utxo: Option<u32>,
    ) -> Result<Self, rgb_lib::Error> {
        let keys = config
            .get_keys(generate_new_kp)
            .map_err(|e| rgb_lib::Error::Internal {
                details: e.to_string(),
            })?;
        let ro = keys.mnemonic.is_empty();

        let data_dir = Path::new(&config.data_dir).join(&config.alias);

        std::fs::create_dir_all(&data_dir)?;

        let mut wallet = Wallet::new(WalletData {
            data_dir: data_dir.to_str().unwrap().to_owned(),
            bitcoin_network: config.net(),
            database_type: DatabaseType::Sqlite,
            max_allocations_per_utxo: max_allocations_per_utxo.unwrap_or(5),
            account_xpub_colored: keys.account_xpub_colored,
            account_xpub_vanilla: keys.account_xpub_vanilla,
            mnemonic: if keys.mnemonic.is_empty() {
                None
            } else {
                Some(keys.mnemonic)
            },
            master_fingerprint: keys.master_fingerprint.clone(),
            vanilla_keychain: None,
            supported_schemas: vec![AssetSchema::Nia],
        })?;

        let online = wallet.go_online(false, config.indexer_address.clone())?;

        Ok(RgbWalletState {
            ro,
            id: keys.master_fingerprint,
            wallet,
            wallet_online: online,
            proxy_host: config.proxy_address.clone(),
        })
    }

    pub fn send_btc(
        &mut self,
        address: &str,
        amount: u64,
        fee_rate: u64,
    ) -> Result<String, rgb_lib::Error> {
        if self.ro {
            return Err(rgb_lib::Error::WatchOnly);
        }

        let tx_id = self.wallet.send_btc(
            self.wallet_online.clone(),
            address.to_owned(),
            amount,
            fee_rate,
            false,
        )?;

        Ok(tx_id)
    }

    pub fn send_token(
        &mut self,
        asset_id: &str,
        recipient: &str,
        amount: u64,
        fee_rate: u64,
    ) -> Result<OperationResult, rgb_lib::Error> {
        if self.ro {
            return Err(rgb_lib::Error::WatchOnly);
        }

        let transport_endpoints = self.proxy_host.clone();
        let recipient_map = HashMap::from([(
            asset_id.to_string(),
            vec![Recipient {
                assignment: rgb_lib::Assignment::Fungible(amount),
                recipient_id: recipient.to_owned(),
                witness_data: None,
                transport_endpoints,
            }],
        )]);
        let result = self.wallet.send(
            self.wallet_online.clone(),
            recipient_map,
            false,
            fee_rate,
            1,
            false,
        )?;
        Ok(result)
    }

    pub fn blind_receive_token(
        &mut self,
        asset_id: Option<String>,
        assigment: rgb_lib::Assignment,
    ) -> Result<ReceiveData, rgb_lib::Error> {
        let transport_endpoints = self.proxy_host.clone();

        let rd = self.wallet.blind_receive(
            asset_id,
            assigment,
            None, // Some(0)
            transport_endpoints,
            2,
        )?;

        Ok(rd)
    }

    pub fn balance_btc(&mut self) -> Result<BtcBalance, rgb_lib::Error> {
        let balance = self
            .wallet
            .get_btc_balance(Some(self.wallet_online.clone()), false)?;
        Ok(balance)
    }

    pub fn balance_token(&mut self, asset_id: &str) -> Result<Balance, rgb_lib::Error> {
        let balance = self.wallet.get_asset_balance(asset_id.to_owned())?;

        Ok(balance)
    }

    pub fn prepare_utxos(&mut self, fee_rate: u64) -> Result<(), rgb_lib::Error> {
        self.wallet.create_utxos(
            self.wallet_online.clone(),
            false,
            None,
            None,
            fee_rate,
            false,
        )?;

        Ok(())
    }

    pub fn refresh(&mut self) -> anyhow::Result<()> {
        self.wallet
            .refresh(self.wallet_online.clone(), None, Vec::new(), false)?;

        Ok(())
    }
}
