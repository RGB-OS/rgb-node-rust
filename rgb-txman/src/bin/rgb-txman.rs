use std::thread::sleep;
use std::time::Duration;

use clap::Parser;

use rgb_lib::wallet::{DatabaseType, WalletData};
use rgb_lib::{generate_keys, AssetSchema, BitcoinNetwork};
use rgb_txman::Config;

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    env_logger::init();

    let res = args.cmd.run(&args.config);
    if let Err(err) = res.as_ref() {
        log::error!("Exit with error: {:#}", err)
    }

    res
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// path to config file
    #[arg(short, long, default_value_t = String::from("config.toml"))]
    config: String,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Debug, Parser)]
enum Cmd {
    #[command(about = "generates new keys")]
    New,

    #[command(about = "generates new rgb wallet state")]
    InitWallet,

    #[command(about = "refresh wallet state")]
    Refresh,

    #[command(about = "issues USDT asset")]
    IssueAsset,

    #[command(about = "prepare colored utxos")]
    AllocateUtxos,

    #[command(about = "get balance")]
    Balance(BalanceCmd),

    #[command(about = "get next address")]
    Address,

    #[command(about = "prepare invoice")]
    Receive(InvoiceCmd),

    #[command(about = "send token")]
    SendToken(SendTokenCmd),
}

impl Cmd {
    pub fn run(&self, cfg_path: &str) -> anyhow::Result<()> {
        if let Self::New = self {
            return gen_keys();
        }

        let cfg = Config::read(cfg_path)?;
        match self {
            Self::New => gen_keys(),
            Self::InitWallet => init_wallet(&cfg),
            Self::Refresh => refresh(&cfg),
            Self::AllocateUtxos => allocate_utxos(&cfg),
            Self::IssueAsset => issue_asset(&cfg),
            Self::Address => get_address(&cfg),
            Self::Balance(cmd) => cmd.balance(&cfg),
            Self::Receive(cmd) => cmd.run(&cfg),
            Self::SendToken(cmd) => cmd.run(&cfg),
        }
    }
}

fn gen_keys() -> anyhow::Result<()> {
    let keys = generate_keys(BitcoinNetwork::Regtest);

    println!("mnemonic = {:#?}", &keys.mnemonic);
    Ok(())
}

fn init_wallet(cfg: &Config) -> anyhow::Result<()> {
    let keys = generate_keys(cfg.net());

    println!("keys: {:#?}", &keys);

    let wallet_data = WalletData {
        data_dir: cfg.data_dir.clone(),
        bitcoin_network: cfg.net(),
        database_type: DatabaseType::Sqlite,
        max_allocations_per_utxo: 5,
        account_xpub_vanilla: keys.account_xpub_vanilla,
        account_xpub_colored: keys.account_xpub_colored,
        mnemonic: Some(keys.mnemonic),
        master_fingerprint: keys.master_fingerprint,
        vanilla_keychain: None,
        supported_schemas: vec![AssetSchema::Nia],
    };
    println!("wallet_data: {:#?}", &wallet_data);

    Ok(())
}

fn issue_asset(cfg: &Config) -> anyhow::Result<()> {
    let mut wallet = rgb_txman::RgbWalletState::new_wallet(cfg, false, None)?;

    let address = wallet.wallet.get_address()?;
    println!("address: {}", address);

    loop {
        let balance = wallet.balance_btc()?;
        println!("balance: {:#?}", balance);
        if balance.vanilla.spendable > 0 {
            break;
        }
        sleep(Duration::from_secs(2));
    }

    wallet.prepare_utxos(2)?;

    let asset = wallet.wallet.issue_asset_nia(
        "USDT".to_owned(),
        "Tether".to_owned(),
        2,
        vec![100_000_000_000],
    )?;
    println!("asset: {:#?}", asset);
    Ok(())
}

fn get_address(cfg: &Config) -> anyhow::Result<()> {
    let mut wallet = rgb_txman::RgbWalletState::new_wallet(cfg, false, None)?;

    let address = wallet.wallet.get_address()?;
    println!("{}", address);
    Ok(())
}

fn refresh(cfg: &Config) -> anyhow::Result<()> {
    let mut wallet = rgb_txman::RgbWalletState::new_wallet(cfg, false, None)?;

    let address = wallet.wallet.get_address()?;
    println!("address: {}", address);

    loop {
        wallet
            .wallet
            .refresh(wallet.wallet_online.clone(), None, vec![], false)?;
        let balance = wallet.balance_btc()?;
        println!("balance: {:#?}", balance);
        sleep(Duration::from_secs(2));
    }
}

fn allocate_utxos(cfg: &Config) -> anyhow::Result<()> {
    let mut wallet = rgb_txman::RgbWalletState::new_wallet(cfg, false, None)?;

    let address = wallet.wallet.get_address()?;
    println!("address: {}", address);

    loop {
        let balance = wallet.balance_btc()?;
        println!("balance: {:#?}", balance);
        if balance.vanilla.spendable > 0 {
            break;
        }
        sleep(Duration::from_secs(2));
    }

    wallet.prepare_utxos(2)?;
    Ok(())
}

#[derive(Debug, Parser)]
struct BalanceCmd {
    #[arg(long, short, help = "RGB asset_id")]
    asset: Option<String>,
}

impl BalanceCmd {
    fn balance(&self, cfg: &Config) -> anyhow::Result<()> {
        let mut wallet = rgb_txman::RgbWalletState::new_wallet(cfg, false, None)?;
        let balance = wallet.balance_btc()?;
        println!("balance: {:#?}", balance);
        if let Some(asset) = self.asset.clone() {
            let meta = wallet.wallet.get_asset_metadata(asset.clone());
            println!("asset: {:#?}", meta);

            let balance = wallet.wallet.get_asset_balance(asset.clone())?;
            println!("asset balance: {:#?}", balance);
        }
        Ok(())
    }
}

#[derive(Debug, Parser)]
struct InvoiceCmd {
    #[arg(long, short, help = "RGB asset_id")]
    asset: Option<String>,
    #[arg(long, help = "amount to recieve")]
    amount: u64,
}

impl InvoiceCmd {
    fn run(&self, cfg: &Config) -> anyhow::Result<()> {
        let mut wallet = rgb_txman::RgbWalletState::new_wallet(cfg, false, None)?;

        let balance = wallet.balance_btc()?;
        println!("balance: {:#?}", balance);

        if let Some(asset) = self.asset.clone() {
            let meta = wallet.wallet.get_asset_metadata(asset.clone());
            println!("asset: {:#?}", meta);

            let balance = wallet.wallet.get_asset_balance(asset)?;
            println!("asset balance: {:#?}", balance);
        }

        wallet.prepare_utxos(2)?;

        let r = wallet.blind_receive_token(self.asset.clone(), rgb_lib::Assignment::Any)?;
        println!("{:#?}", r);

        println!("{}", r.recipient_id);
        Ok(())
    }
}

#[derive(Debug, Parser)]
struct SendTokenCmd {
    #[arg(long, short, help = "RGB asset_id")]
    asset: String,
    #[arg(long, help = "amount to recieve")]
    amount: u64,
    #[arg(long, short)]
    recipient: String,
}

impl SendTokenCmd {
    fn run(&self, cfg: &Config) -> anyhow::Result<()> {
        let mut wallet = rgb_txman::RgbWalletState::new_wallet(cfg, false, None)?;

        let result = wallet.send_token(&self.asset, &self.recipient, self.amount, 2)?;
        println!("{:#?}", result);

        Ok(())
    }
}
