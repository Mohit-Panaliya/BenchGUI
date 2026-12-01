use crate::bench;
use loco_rs::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
pub struct SiteName { pub site: String }

#[derive(Debug, Deserialize)]
pub struct NginxPortParams { pub port: String }

#[derive(Debug, Deserialize)]
pub struct SslParams { pub site: String, pub certificate: String, pub key: String }

#[derive(Debug, Deserialize)]
pub struct UrlRootParams { pub site: String, pub url: String }

#[derive(Debug, Deserialize)]
pub struct SetupParams { pub component: String }

#[derive(Debug, Deserialize)]
pub struct RenewParams { pub site: String, pub email: Option<String> }

fn cmd_json(res: bench::CommandResult) -> Response {
    format::json(json!({
        "success": res.success,
        "exit_code": res.exit_code,
        "stdout": res.stdout,
        "stderr": res.stderr,
        "command": res.command,
    })).unwrap()
}

#[debug_handler]
pub async fn enable_production(State(_ctx): State<AppContext>) -> Result<Response> {
    let r = bench::run_bench(&["setup", "production"]).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn disable_production(State(_ctx): State<AppContext>) -> Result<Response> {
    let r = bench::run_bench(&["disable-production"]).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn nginx_port(State(_ctx): State<AppContext>, Json(p): Json<NginxPortParams>) -> Result<Response> {
    let r = bench::run_bench(&["set-nginx-port", p.port.as_str()]).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn ssl(State(_ctx): State<AppContext>, Json(p): Json<SslParams>) -> Result<Response> {
    let args = vec!["set-ssl-certificate", "--site", p.site.as_str(), p.certificate.as_str()];
    let r = bench::run_bench(&args).await;
    // also set key
    let args2 = vec!["set-ssl-key", "--site", p.site.as_str(), p.key.as_str()];
    let r2 = bench::run_bench(&args2).await;
    Ok(cmd_json(if !r.success { r } else { r2 }))
}

#[debug_handler]
pub async fn url_root(State(_ctx): State<AppContext>, Json(p): Json<UrlRootParams>) -> Result<Response> {
    let args = vec!["set-url-root", p.url.as_str(), "--site", p.site.as_str()];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn renew_letsencrypt(State(_ctx): State<AppContext>, Json(p): Json<RenewParams>) -> Result<Response> {
    let mut args = vec!["renew-lets-encrypt", "--site", p.site.as_str()];
    if let Some(e) = &p.email { args.push("--email"); args.push(e.as_str()); }
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn setup(State(_ctx): State<AppContext>, Json(p): Json<SetupParams>) -> Result<Response> {
    let r = bench::run_bench(&["setup", p.component.as_str()]).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn restart(State(_ctx): State<AppContext>) -> Result<Response> {
    let r = bench::run_bench(&["restart"]).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn socketio(State(_ctx): State<AppContext>) -> Result<Response> {
    let r = bench::run_bench(&["socketio"]).await;
    Ok(cmd_json(r))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/deploy")
        .add("/production/enable", post(enable_production))
        .add("/production/disable", post(disable_production))
        .add("/nginx-port", post(nginx_port))
        .add("/ssl", post(ssl))
        .add("/url-root", post(url_root))
        .add("/renew-letsencrypt", post(renew_letsencrypt))
        .add("/setup", post(setup))
        .add("/restart", post(restart))
        .add("/socketio", post(socketio))
}
