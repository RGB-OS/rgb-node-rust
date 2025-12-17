use std::collections::BTreeMap;

use rgb_lib::wallet;
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use crate::Config;
use crate::RgbWalletState;

type RResult<T> = Result<T, rgb_lib::Error>;

#[derive(Clone)]
pub struct WalletCtx {
    id: Option<String>,
    handle: mpsc::Sender<WalletCmd>,
}

impl WalletCtx {
    pub fn new(cfg: Config, tasker: &TaskTracker) -> Self {
        let (wt, tx) = WalletThread::new(cfg);

        tasker.spawn_blocking(move || {
            wt.spawn();
        });

        WalletCtx {
            id: None,
            handle: tx,
        }
    }

    pub async fn refresh_task(self, cancel: CancellationToken) {
        loop {
            let _ = self
                .handle
                .send(WalletCmd::Refresh {
                    id: self.id.clone(),
                })
                .await;

            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(5)) => {
                    continue;
               }

                _ = cancel.cancelled() => {
                    log::info!("refresh wallet task cancelled");
                    break;
                }
            };
        }
    }

    async fn send_cmd<T>(
        &self,
        cmd: WalletCmd,
        recv: oneshot::Receiver<Result<T, rgb_lib::Error>>,
    ) -> Result<T, rgb_lib::Error> {
        let _ = self.handle.send(cmd).await.is_ok();
        match recv.await {
            Ok(Ok(val)) => Ok(val),
            Ok(Err(e)) => Err(e),
            _ => Err(err_dead_thread()),
        }
    }

    pub fn with_id(&self, id: String) -> Self {
        let mut c = self.clone();
        c.id = Some(id);
        c
    }

    pub async fn for_ro_wallet(
        &self,
        xpub_colored: String,
        xpub_vanilla: String,
        master_fingerprint: String,
    ) -> Result<Self, rgb_lib::Error> {
        let id = master_fingerprint.clone();
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::AddReadOnlyWallet {
            xpub_colored,
            xpub_vanilla,
            master_fingerprint,
            resp,
        };

        self.send_cmd(cmd, recv).await?;

        let mut c = self.clone();
        c.id = Some(id);
        Ok(c)
    }

    pub async fn address(&self) -> Result<AddressRes, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::Address {
            id: self.id.clone(),
            resp,
        };

        self.send_cmd(cmd, recv).await
    }

    pub async fn transfers(&self) -> Result<Vec<rgb_lib::wallet::Transfer>, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::Transfers {
            id: self.id.clone(),
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn transfers_by_asset(
        &self,
        asset_id: &str,
    ) -> Result<Vec<rgb_lib::wallet::Transfer>, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::TransfersByAsset {
            id: self.id.clone(),
            asset_id: asset_id.to_owned(),
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn transactions(&self) -> Result<Vec<rgb_lib::wallet::Transaction>, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::Transactions {
            id: self.id.clone(),
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn list_unspends(&self) -> Result<Vec<rgb_lib::wallet::Unspent>, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::ListUnspends {
            id: self.id.clone(),
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn assets(&self) -> Result<rgb_lib::wallet::Assets, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::Assets {
            id: self.id.clone(),
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn asset_info(
        &self,
        asset_id: &str,
    ) -> Result<rgb_lib::wallet::Metadata, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::AssetInfo {
            id: self.id.clone(),
            asset_id: asset_id.to_owned(),
            resp,
        };

        self.send_cmd(cmd, recv).await
    }

    pub async fn balance_btc(&self) -> Result<rgb_lib::wallet::BtcBalance, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::BtcBalance {
            id: self.id.clone(),
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn balance_token(
        &self,
        asset_id: &str,
    ) -> Result<rgb_lib::wallet::Balance, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::TokenBalance {
            id: self.id.clone(),
            asset_id: asset_id.to_owned(),
            resp,
        };

        self.send_cmd(cmd, recv).await
    }

    pub async fn prepare_utxos(&self) -> Result<bool, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::PrepareUtxo {
            id: self.id.clone(),
            fee_rate: 1, // FIXME
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn receive_token(
        &self,
        req: ReceiveReq,
    ) -> Result<rgb_lib::wallet::ReceiveData, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::Receive {
            id: self.id.clone(),
            req: req.to_owned(),
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn send_btc(
        &self,
        req: SendBtcReq,
    ) -> Result<wallet::OperationResult, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::SendBtc {
            id: self.id.clone(),
            req: req.to_owned(),
            resp,
        };

        self.send_cmd(cmd, recv).await
    }

    pub async fn send_token(
        &self,
        req: SendTokenReq,
    ) -> Result<rgb_lib::wallet::OperationResult, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::SendToken {
            id: self.id.clone(),
            req: req.to_owned(),
            resp,
        };

        self.send_cmd(cmd, recv).await
    }

    pub async fn issue_nia_token(
        &self,
        req: IssueNiaReq,
    ) -> Result<rgb_lib::wallet::AssetNIA, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::IssueNiaToken {
            id: self.id.clone(),
            req: req.to_owned(),
            resp,
        };
        self.send_cmd(cmd, recv).await
    }
    pub async fn create_utxo_begin(
        &self,
        req: CreateUtxoBeginReq,
    ) -> Result<String, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::CreateUtxoBegin {
            id: self.id.clone(),
            req,
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn create_utxo_end(&self, signed_psbt: String) -> Result<usize, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::CreateUtxoEnd {
            id: self.id.clone(),
            psbt: signed_psbt,
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn fail_transfer(
        &self,
        batch_transfer_idx: Option<i32>,
        no_asset_only: bool,
    ) -> Result<bool, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::FailTransfer {
            id: self.id.clone(),
            batch_transfer_idx,
            no_asset_only,
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn send_begin(&self, req: SendBeginReq) -> Result<String, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::SendBegin {
            id: self.id.clone(),
            req,
            resp,
        };
        self.send_cmd(cmd, recv).await
    }

    pub async fn send_end(
        &self,
        signed_psbt: String,
    ) -> Result<wallet::OperationResult, rgb_lib::Error> {
        let (resp, recv) = oneshot::channel();
        let cmd = WalletCmd::SendEnd {
            id: self.id.clone(),
            psbt: signed_psbt,
            resp,
        };
        self.send_cmd(cmd, recv).await
    }
}

fn err_dead_thread() -> rgb_lib::Error {
    rgb_lib::Error::Internal {
        details: "wallet thread is dead".to_string(),
    }
}

pub(crate) struct WalletThread {
    pub(crate) cfg: Config,
    pub(crate) rx: mpsc::Receiver<WalletCmd>,
}

impl WalletThread {
    pub(crate) fn new(cfg: Config) -> (Self, mpsc::Sender<WalletCmd>) {
        let (tx, rx) = mpsc::channel::<WalletCmd>(32);

        let wt = WalletThread { cfg: cfg, rx };
        (wt, tx)
    }

    pub(crate) fn spawn(mut self) {
        log::info!("try to init wallet");

        let default_wallet = RgbWalletState::new_wallet(&self.cfg, false, None).unwrap();
        let default_id = default_wallet.id.clone();
        let mut multi_wstate = BTreeMap::new();
        multi_wstate.insert(default_id.clone(), default_wallet);

        while let Some(cmd) = self.rx.blocking_recv() {
            let ok = match cmd {
                WalletCmd::Address { id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };

                    match wallet_state.wallet.get_address() {
                        Ok(a) => resp.send(Ok(AddressRes { address: a })).is_ok(),
                        Err(err) => {
                            log::error!("can't get address: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::FailTransfer {
                    id,
                    batch_transfer_idx,
                    no_asset_only,
                    resp,
                } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };

                    match wallet_state.wallet.fail_transfers(
                        wallet_state.wallet_online.clone(),
                        batch_transfer_idx,
                        no_asset_only,
                        false,
                    ) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't token balance: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::Transfers { id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };

                    match wallet_state.wallet.list_transfers(None) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't token balance: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::TransfersByAsset { id, asset_id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };

                    match wallet_state.wallet.list_transfers(Some(asset_id)) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't token balance: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }

                WalletCmd::Transactions { id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };

                    match wallet_state
                        .wallet
                        .list_transactions(Some(wallet_state.wallet_online.clone()), false)
                    {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't token balance: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }

                WalletCmd::ListUnspends { id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };

                    match wallet_state.wallet.list_unspents(
                        Some(wallet_state.wallet_online.clone()),
                        false,
                        false,
                    ) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't list unspends: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::Assets { id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.wallet.list_assets(Vec::new()) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't token balance: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::AssetInfo { id, asset_id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.wallet.get_asset_metadata(asset_id) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't token balance: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::BtcBalance { id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.balance_btc() {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't btc balance: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::TokenBalance { id, asset_id, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.balance_token(&asset_id) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't token balance: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::Receive { id, req, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.blind_receive_token(
                        req.asset_id,
                        rgb_lib::Assignment::Fungible(req.amount),
                    ) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't init blind recieve: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::CreateUtxoBegin { id, req, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.wallet.create_utxos_begin(
                        wallet_state.wallet_online.clone(),
                        req.up_to,
                        req.num,
                        req.size,
                        req.fee_rate,
                        false,
                    ) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't send btc: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::CreateUtxoEnd { id, psbt, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.wallet.create_utxos_end(
                        wallet_state.wallet_online.clone(),
                        psbt,
                        false,
                    ) {
                        Ok(val) => resp.send(Ok(val as usize)).is_ok(),
                        Err(err) => {
                            log::error!("can't send btc: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::SendBegin { id, req, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.wallet.send_begin(
                        wallet_state.wallet_online.clone(),
                        req.recipient_map,
                        req.donation,
                        req.fee_rate,
                        req.min_confirmations,
                    ) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't send btc: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::SendEnd { id, psbt, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.wallet.send_end(
                        wallet_state.wallet_online.clone(),
                        psbt,
                        false,
                    ) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't send btc: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::SendBtc { id, req, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.send_btc(&req.address, req.amount, req.fee_rate) {
                        Ok(val) => resp
                            .send(Ok(wallet::OperationResult {
                                txid: val,
                                batch_transfer_idx: 0,
                            }))
                            .is_ok(),
                        Err(err) => {
                            log::error!("can't send btc: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::SendToken { id, req, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.send_token(
                        &req.asset_id,
                        &req.recipient_id,
                        req.amount,
                        req.fee_rate,
                    ) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't send token: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::PrepareUtxo { id, fee_rate, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    match wallet_state.prepare_utxos(fee_rate) {
                        Ok(_) => resp.send(Ok(true)).is_ok(),
                        Err(err) => {
                            log::error!("can't prepare utxos: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::IssueNiaToken { id, req, resp } => {
                    let id = id.as_ref().unwrap_or(&default_id);
                    let Some(wallet_state) = multi_wstate.get_mut(id) else {
                        log::warn!("wallet not found");
                        continue;
                    };
                    if let Err(err) = wallet_state.prepare_utxos(req.fee_rate) {
                        log::error!("can't prepare utxos: {:?}", err);
                    }

                    match wallet_state.wallet.issue_asset_nia(
                        req.ticker,
                        req.name,
                        req.precision,
                        vec![req.premine],
                    ) {
                        Ok(val) => resp.send(Ok(val)).is_ok(),
                        Err(err) => {
                            log::error!("can't issue token: {:?}", err);
                            resp.send(Err(err)).is_ok()
                        }
                    }
                }
                WalletCmd::Refresh { id } => {
                    match id {
                        Some(id) => {
                            let Some(wallet_state) = multi_wstate.get_mut(&id) else {
                                log::warn!("wallet not found");
                                continue;
                            };
                            if let Err(err) = wallet_state.refresh() {
                                log::error!("can't refresh wallet: error={:?}", err);
                            }
                        }
                        None => {
                            for (id, wallet_state) in multi_wstate.iter_mut() {
                                if let Err(err) = wallet_state.refresh() {
                                    log::error!("can't refresh wallet: id={id} error={:?}", err);
                                }
                            }
                        }
                    }

                    true
                }
                WalletCmd::AddReadOnlyWallet {
                    xpub_colored: xpub_col,
                    xpub_vanilla: xpub_van,
                    master_fingerprint,
                    resp,
                } => {
                    if multi_wstate.get(&master_fingerprint).is_some() {
                        let _ = resp.send(Ok(true)).ok();
                        continue;
                    };

                    let w = RgbWalletState::new_ro_wallet(
                        &self.cfg,
                        xpub_col,
                        xpub_van,
                        master_fingerprint.clone(),
                        None,
                    );
                    match w {
                        Ok(wallet) => {
                            multi_wstate.insert(master_fingerprint, wallet);
                            resp.send(Ok(true)).is_ok()
                        }
                        Err(err) => {
                            log::error!("can't refresh wallet: {:?}", err);
                            resp.send(Ok(false)).is_ok()
                        }
                    }
                }
            };

            if !ok {
                log::error!("unable to send cmd response");
            }
        }
    }
}

pub(crate) enum WalletCmd {
    Refresh {
        id: Option<String>,
    },
    Address {
        id: Option<String>,
        resp: oneshot::Sender<RResult<AddressRes>>,
    },
    Assets {
        id: Option<String>,
        resp: oneshot::Sender<RResult<wallet::Assets>>,
    },
    Transfers {
        id: Option<String>,
        resp: oneshot::Sender<RResult<Vec<wallet::Transfer>>>,
    },
    FailTransfer {
        id: Option<String>,
        batch_transfer_idx: Option<i32>,
        no_asset_only: bool,
        resp: oneshot::Sender<RResult<bool>>,
    },
    TransfersByAsset {
        id: Option<String>,
        asset_id: String,
        resp: oneshot::Sender<RResult<Vec<wallet::Transfer>>>,
    },
    Transactions {
        id: Option<String>,
        resp: oneshot::Sender<RResult<Vec<wallet::Transaction>>>,
    },
    ListUnspends {
        id: Option<String>,
        resp: oneshot::Sender<RResult<Vec<wallet::Unspent>>>,
    },
    AssetInfo {
        id: Option<String>,
        asset_id: String,
        resp: oneshot::Sender<RResult<wallet::Metadata>>,
    },
    BtcBalance {
        id: Option<String>,
        resp: oneshot::Sender<RResult<wallet::BtcBalance>>,
    },
    TokenBalance {
        id: Option<String>,
        asset_id: String,
        resp: oneshot::Sender<RResult<wallet::Balance>>,
    },
    PrepareUtxo {
        id: Option<String>,
        fee_rate: u64,
        resp: oneshot::Sender<RResult<bool>>,
    },
    Receive {
        id: Option<String>,
        req: ReceiveReq,
        resp: oneshot::Sender<RResult<wallet::ReceiveData>>,
    },
    SendBtc {
        id: Option<String>,
        req: SendBtcReq,
        resp: oneshot::Sender<RResult<wallet::OperationResult>>,
    },
    SendToken {
        id: Option<String>,
        req: SendTokenReq,
        resp: oneshot::Sender<RResult<wallet::OperationResult>>,
    },
    IssueNiaToken {
        id: Option<String>,
        req: IssueNiaReq,
        resp: oneshot::Sender<RResult<wallet::AssetNIA>>,
    },
    CreateUtxoBegin {
        id: Option<String>,
        req: CreateUtxoBeginReq,
        resp: oneshot::Sender<RResult<String>>,
    },
    CreateUtxoEnd {
        id: Option<String>,
        psbt: String,
        resp: oneshot::Sender<RResult<usize>>,
    },
    SendBegin {
        id: Option<String>,
        req: SendBeginReq,
        resp: oneshot::Sender<RResult<String>>,
    },
    SendEnd {
        id: Option<String>,
        psbt: String,
        resp: oneshot::Sender<RResult<wallet::OperationResult>>,
    },
    AddReadOnlyWallet {
        xpub_colored: String,
        xpub_vanilla: String,
        master_fingerprint: String, // wallet id
        resp: oneshot::Sender<RResult<bool>>,
    },
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct AddressRes {
    pub address: String,
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct ReceiveReq {
    pub asset_id: Option<String>,
    pub amount: u64,
}
#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct SendBtcReq {
    pub address: String,
    pub amount: u64,
    pub fee_rate: u64,
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct SendTokenReq {
    pub asset_id: String,
    pub amount: u64,
    pub recipient_id: String,
    pub fee_rate: u64,
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct SendPairReq {
    pub asset_id: String,
    pub amount: u64,
    pub recipient_id: String,
    pub btc_address: String,
    pub btc_amount: u64,
    pub fee_rate: u64,
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct IssueNiaReq {
    pub ticker: String,
    pub name: String,
    pub precision: u8,
    pub premine: u64,
    pub fee_rate: u64,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUtxoBeginReq {
    pub up_to: bool,
    pub num: Option<u8>,
    pub size: Option<u32>,
    pub fee_rate: u64,
}

#[derive(serde::Deserialize)]
pub struct SendBeginReq {
    pub recipient_map: std::collections::HashMap<String, Vec<rgb_lib::wallet::Recipient>>,
    pub donation: bool,
    pub fee_rate: u64,
    pub min_confirmations: u8,
}
