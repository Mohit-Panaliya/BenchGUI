use crate::bench;
use loco_rs::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
pub struct SiteName {
    pub site: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateSiteParams {
    pub site: String,
    pub admin_password: Option<String>,
    pub mariadb_root_password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InstallAppParams {
    pub site: String,
    pub app: String,
}

#[derive(Debug, Deserialize)]
pub struct RemoveAppParams {
    pub site: String,
    pub app: String,
}

#[derive(Debug, Deserialize)]
pub struct GetAppParams {
    pub url: String,
    pub branch: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RunCommandParams {
    pub args: Vec<String>,
    pub site: Option<String>,
}

fn cmd_json(res: bench::CommandResult) -> Response {
    format::json(json!({
        "success": res.success,
        "exit_code": res.exit_code,
        "stdout": res.stdout,
        "stderr": res.stderr,
        "command": res.command,
    }))
    .unwrap()
}

#[debug_handler]
pub async fn info(State(_ctx): State<AppContext>) -> Result<Response> {
    let r = bench::bench_version().await;
    let root = bench::bench_root();
    let is_bench = bench::is_bench_root(&root);
    Ok(format::json(json!({
        "bench_root": root.display().to_string(),
        "is_bench_root": is_bench,
        "version": r.stdout.trim(),
        "success": r.success,
    }))
    .unwrap())
}

#[debug_handler]
pub async fn list_sites(State(_ctx): State<AppContext>) -> Result<Response> {
    let r = bench::list_sites().await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn create_site(
    State(_ctx): State<AppContext>,
    Json(params): Json<CreateSiteParams>,
) -> Result<Response> {
    let mut full_args: Vec<String> = vec!["new-site".to_string(), params.site.clone()];
    full_args.push("--mariadb-root-password".to_string());
    full_args.push(params.mariadb_root_password.clone().unwrap_or_else(|| "admin".to_string()));
    full_args.push("--admin-password".to_string());
    full_args.push(params.admin_password.clone().unwrap_or_else(|| "admin".to_string()));
    let refs: Vec<&str> = full_args.iter().map(|s| s.as_str()).collect();
    let r = bench::run_bench(&refs).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn drop_site(
    State(_ctx): State<AppContext>,
    Json(params): Json<SiteName>,
) -> Result<Response> {
    let args = vec!["drop-site", params.site.as_str(), "--force"];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn use_site(
    State(_ctx): State<AppContext>,
    Json(params): Json<SiteName>,
) -> Result<Response> {
    let args = vec!["use", params.site.as_str()];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn maintenance_mode(
    State(_ctx): State<AppContext>,
    Json(params): Json<serde_json::Value>,
) -> Result<Response> {
    let site = params["site"].as_str().unwrap_or("").to_string();
    let on = params["on"].as_bool().unwrap_or(false);
    let val = if on { "on" } else { "off" };
    let args = vec!["--site", site.as_str(), "set-maintenance-mode", val];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn migrate_site(
    State(_ctx): State<AppContext>,
    Json(params): Json<SiteName>,
) -> Result<Response> {
    let args = vec!["--site", params.site.as_str(), "migrate"];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn backup_site(
    State(_ctx): State<AppContext>,
    Json(params): Json<SiteName>,
) -> Result<Response> {
    let args = vec!["--site", params.site.as_str(), "backup"];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn clear_cache(
    State(_ctx): State<AppContext>,
    Json(params): Json<SiteName>,
) -> Result<Response> {
    let args = vec!["--site", params.site.as_str(), "clear-cache"];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn developer_mode(
    State(_ctx): State<AppContext>,
    Json(params): Json<serde_json::Value>,
) -> Result<Response> {
    let site = params["site"].as_str().unwrap_or("").to_string();
    let on = params["on"].as_bool().unwrap_or(false);
    let val = if on { "1" } else { "0" };
    let args = vec!["--site", site.as_str(), "set-config", "developer_mode", val];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn set_config(
    State(_ctx): State<AppContext>,
    Json(params): Json<serde_json::Value>,
) -> Result<Response> {
    let site = params["site"].as_str().unwrap_or("").to_string();
    let key = params["key"].as_str().unwrap_or("").to_string();
    let value = params["value"].as_str().unwrap_or("").to_string();
    let args = vec!["--site", site.as_str(), "set-config", key.as_str(), value.as_str()];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn site_apps(
    State(_ctx): State<AppContext>,
    Json(params): Json<SiteName>,
) -> Result<Response> {
    let args = vec!["--site", params.site.as_str(), "list-apps"];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn list_apps(State(_ctx): State<AppContext>) -> Result<Response> {
    let r = bench::run_bench(&["version"]).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn install_app(
    State(_ctx): State<AppContext>,
    Json(params): Json<InstallAppParams>,
) -> Result<Response> {
    let args = vec!["--site", params.site.as_str(), "install-app", params.app.as_str()];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn remove_app(
    State(_ctx): State<AppContext>,
    Json(params): Json<RemoveAppParams>,
) -> Result<Response> {
    let args = vec!["--site", params.site.as_str(), "remove-app", params.app.as_str()];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn get_app(
    State(_ctx): State<AppContext>,
    Json(params): Json<GetAppParams>,
) -> Result<Response> {
    let mut args = vec!["get-app".to_string(), params.url.clone()];
    if let Some(b) = &params.branch {
        args.push("--branch".to_string());
        args.push(b.clone());
    }
    let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let r = bench::run_bench(&refs).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn uninstall_app(
    State(_ctx): State<AppContext>,
    Json(params): Json<InstallAppParams>,
) -> Result<Response> {
    let args = vec!["--site", params.site.as_str(), "uninstall-app", params.app.as_str()];
    let r = bench::run_bench(&args).await;
    Ok(cmd_json(r))
}

#[debug_handler]
pub async fn run_command(
    State(_ctx): State<AppContext>,
    Json(params): Json<RunCommandParams>,
) -> Result<Response> {
    let mut args: Vec<String> = Vec::new();
    if let Some(s) = &params.site {
        args.push("--site".to_string());
        args.push(s.clone());
    }
    args.extend(params.args.clone());
    let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let r = bench::run_bench(&refs).await;
    Ok(cmd_json(r))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/bench")
        .add("/info", get(info))
        .add("/sites", get(list_sites))
        .add("/sites", post(create_site))
        .add("/sites/drop", post(drop_site))
        .add("/sites/use", post(use_site))
        .add("/sites/maintenance", post(maintenance_mode))
        .add("/sites/migrate", post(migrate_site))
        .add("/sites/backup", post(backup_site))
        .add("/sites/clear-cache", post(clear_cache))
        .add("/sites/developer-mode", post(developer_mode))
        .add("/sites/set-config", post(set_config))
        .add("/sites/apps", post(site_apps))
        .add("/apps", get(list_apps))
        .add("/apps/install", post(install_app))
        .add("/apps/remove", post(remove_app))
        .add("/apps/uninstall", post(uninstall_app))
        .add("/apps/get", post(get_app))
        .add("/command", post(run_command))
}
