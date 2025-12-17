use actix_web::web::{Data, Json, Path};
use api_core::api_errors::{ApiError, internal_server_error};
use rgb_lib::wallet::{self, BtcBalance};
use rgb_txman::*;

pub async fn address(ctx: Data<WalletCtx>) -> Result<Json<AddressRes>, ApiError> {
    match ctx.address().await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn transfers(
    ctx: Data<WalletCtx>,
) -> Result<Json<Vec<rgb_lib::wallet::Transfer>>, ApiError> {
    match ctx.transfers().await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn transfers_by_asset(
    ctx: Data<WalletCtx>,
    asset_id: Path<String>,
) -> Result<Json<Vec<rgb_lib::wallet::Transfer>>, ApiError> {
    match ctx.transfers_by_asset(&asset_id).await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn transactions(
    ctx: Data<WalletCtx>,
) -> Result<Json<Vec<rgb_lib::wallet::Transaction>>, ApiError> {
    match ctx.transactions().await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn assets(ctx: Data<WalletCtx>) -> Result<Json<rgb_lib::wallet::Assets>, ApiError> {
    match ctx.assets().await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn asset_info(
    ctx: Data<WalletCtx>,
    asset_id: Path<String>,
) -> Result<Json<rgb_lib::wallet::Metadata>, ApiError> {
    match ctx.asset_info(&asset_id).await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn balance_btc(ctx: Data<WalletCtx>) -> Result<Json<BtcBalance>, ApiError> {
    match ctx.balance_btc().await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn balance_token(
    ctx: Data<WalletCtx>,
    asset_id: Path<String>,
) -> Result<Json<rgb_lib::wallet::Balance>, ApiError> {
    match ctx.balance_token(&asset_id).await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn prepare_utxos(ctx: Data<WalletCtx>) -> Result<Json<bool>, ApiError> {
    match ctx.prepare_utxos().await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn receive_token(
    ctx: Data<WalletCtx>,
    req: Json<ReceiveReq>,
) -> Result<Json<rgb_lib::wallet::ReceiveData>, ApiError> {
    match ctx.receive_token(req.0).await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn send_btc(
    ctx: Data<WalletCtx>,
    req: Json<SendBtcReq>,
) -> Result<Json<wallet::OperationResult>, ApiError> {
    match ctx.send_btc(req.0).await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn send_token(
    ctx: Data<WalletCtx>,
    req: Json<SendTokenReq>,
) -> Result<Json<rgb_lib::wallet::OperationResult>, ApiError> {
    match ctx.send_token(req.0).await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}

pub async fn issue_nia_token(
    ctx: Data<WalletCtx>,
    req: Json<IssueNiaReq>,
) -> Result<Json<rgb_lib::wallet::AssetNIA>, ApiError> {
    match ctx.issue_nia_token(req.0).await {
        Ok(v) => Ok(Json(v)),
        Err(e) => {
            log::error!("{:?}", e);
            Err(internal_server_error())
        }
    }
}
