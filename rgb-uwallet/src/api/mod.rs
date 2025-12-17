use actix_web::Scope;
use actix_web::web::{Data, get, post, resource, scope};
use api_core::server::APIProvider;
use rgb_txman::*;
use tokio_util::sync::CancellationToken;

mod node_api;
mod resty_v2;
mod swagger;

#[derive(Clone)]
pub struct WalletSrv {
    pub ctx: WalletCtx,
}

impl WalletSrv {
    pub fn spawn_jobs(&self, cancel: CancellationToken) {
        // This task don't have any persistent state.
        // So, we don't care about gracefull shutdown of this task.
        let ctx = self.ctx.clone();

        log::info!("refresh wallet state");
        tokio::spawn(async move { ctx.refresh_task(cancel).await });
    }
}

impl APIProvider for WalletSrv {
    fn name(&self) -> &'static str {
        "uwallet"
    }

    fn service(&self) -> Scope {
        scope("/")
            .app_data(Data::new(self.ctx.clone()))
            .service(resource("/healthcheck").route(get().to(healthcheck)))
            .service(resource("/version").route(get().to(version)))
            .service(resource("/swagger").route(get().to(swagger::ui)))
            .service(resource("/swagger/swagger.yaml").route(get().to(swagger::spec)))
            .service(
                scope("/rgb-uwlt")
                    .service(resource("/address").route(get().to(resty_v2::address)))
                    .service(resource("/transfers").route(get().to(resty_v2::transfers)))
                    .service(
                        resource("/transfers/{asset_id}")
                            .route(get().to(resty_v2::transfers_by_asset)),
                    )
                    .service(resource("/transactions").route(get().to(resty_v2::transactions)))
                    .service(resource("/assets").route(get().to(resty_v2::assets)))
                    .service(resource("/assets/{asset_id}").route(get().to(resty_v2::asset_info)))
                    .service(resource("/balance/btc").route(get().to(resty_v2::balance_btc)))
                    .service(
                        resource("/balance/{asset_id}").route(get().to(resty_v2::balance_token)),
                    )
                    .service(resource("/prepare-utxos").route(post().to(resty_v2::prepare_utxos)))
                    .service(resource("/receive").route(post().to(resty_v2::receive_token)))
                    .service(resource("/send-btc").route(post().to(resty_v2::send_btc)))
                    .service(resource("/send-token").route(post().to(resty_v2::send_token)))
                    .service(resource("/issue-nia").route(post().to(resty_v2::issue_nia_token))),
            )
            .service(
                scope("/wallet")
                    .service(resource("/register").route(post().to(node_api::register)))
                    .service(resource("/listunspents").route(post().to(node_api::list_unspents)))
                    .service(
                        resource("/createutxosbegin")
                            .route(post().to(node_api::create_utxos_begin)),
                    )
                    .service(
                        resource("/createutxosend").route(post().to(node_api::create_utxos_end)),
                    )
                    .service(resource("/listassets").route(post().to(node_api::list_assets)))
                    .service(resource("/btcbalance").route(post().to(node_api::btc_balance)))
                    .service(resource("/address").route(post().to(node_api::address)))
                    .service(resource("/issuenia").route(post().to(node_api::issue_nia)))
                    .service(resource("/assetbalance").route(post().to(node_api::asset_balance)))
                    .service(resource("/sendbegin").route(post().to(node_api::send_begin)))
                    .service(resource("/sendend").route(post().to(node_api::send_end)))
                    .service(resource("/blindreceive").route(post().to(node_api::blind_receive)))
                    .service(resource("/failtransfers").route(post().to(node_api::fail_transfers)))
                    .service(
                        resource("/listtransactions").route(post().to(node_api::list_transactions)),
                    )
                    .service(resource("/listtransfers").route(post().to(node_api::list_transfers)))
                    .service(resource("/refresh").route(post().to(node_api::refresh)))
                    .service(resource("/drop").route(post().to(node_api::drop))),
            )
    }
}

async fn healthcheck() -> impl actix_web::Responder {
    actix_web::HttpResponse::Ok().finish()
}

async fn version() -> impl actix_web::Responder {
    let info = get_app_info();
    actix_web::HttpResponse::Ok().json(info)
}

#[derive(serde::Serialize)]
pub struct AppInfo {
    pub app: &'static str,
    pub version: &'static str,
    pub build: &'static str,
    pub commit: &'static str,
}

fn get_app_info() -> AppInfo {
    const APP: &str = env!("CARGO_CRATE_NAME");
    const PKG_VERSION: &str = env!("CARGO_PKG_VERSION");

    #[inline]
    fn git_version() -> &'static str {
        option_env!("GIT_VERSION").unwrap_or("n/a")
    }

    #[inline]
    fn git_commit() -> &'static str {
        option_env!("GIT_COMMIT").unwrap_or("n/a")
    }

    AppInfo {
        app: APP,
        version: PKG_VERSION,
        build: git_version(),
        commit: git_commit(),
    }
}
