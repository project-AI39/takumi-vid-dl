use serde::Serialize;
use std::sync::OnceLock;
use takumi_vid_dl::core::progress::ProgressEvent;
use takumi_vid_dl::infra::workspace;
use tauri::{AppHandle, Emitter};
use tauri_plugin_dialog::DialogExt;

#[derive(Clone, Serialize)]
pub struct LogLine {
    pub text: String,
    pub stderr: bool,
}

static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();

pub struct TauriEventSink {
    pub app: AppHandle,
}

pub struct TauriLineSink {
    pub app: AppHandle,
}

impl takumi_vid_dl::core::output::LineSink for TauriLineSink {
    fn line(&self, text: &str, stderr: bool) {
        let _ = self.app.emit(
            "log",
            LogLine {
                text: text.to_string(),
                stderr,
            },
        );
    }
}

impl takumi_vid_dl::core::progress::EventSink for TauriEventSink {
    fn emit(&self, event: ProgressEvent) {
        let _ = self.app.emit("progress", event);
    }
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! from Tauri + Svelte", name)
}

#[tauri::command]
async fn fetch_ytdlp_help() -> Result<Vec<takumi_vid_dl::core::help::OptionEntry>, String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = executable.parent().ok_or("no parent")?.to_path_buf();
    let detected = takumi_vid_dl::core::layout::detect().map_err(|e| e.to_string())?;
    let workspace =
        takumi_vid_dl::infra::workspace::discover(&root, detected).map_err(|e| e.to_string())?;
    let path = workspace.paths.ytdlp_exe(workspace.platform);
    let text = takumi_vid_dl::core::help::fetch_help(&path).map_err(|e| e.to_string())?;
    Ok(takumi_vid_dl::core::help::parse_help(&text))
}

#[tauri::command]
async fn load_templates() -> Result<Vec<String>, String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = executable.parent().ok_or("no parent")?.to_path_buf();
    let detected = takumi_vid_dl::core::layout::detect().map_err(|e| e.to_string())?;
    let workspace =
        takumi_vid_dl::infra::workspace::discover(&root, detected).map_err(|e| e.to_string())?;
    let path = workspace.app_root.join("templates.txt");
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let lines: Vec<String> = text
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    Ok(lines)
}

#[tauri::command]
async fn bootstrap() -> Result<(), String> {
    let app = APP_HANDLE.get().cloned().ok_or("app handle not set")?;
    let sink = TauriEventSink { app: app.clone() };
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = executable.parent().ok_or("no parent")?.to_path_buf();
    let detected = takumi_vid_dl::core::layout::detect().map_err(|e| e.to_string())?;
    let workspace = workspace::discover(&root, detected).map_err(|e| e.to_string())?;
    let state = workspace::load(&workspace.state_path).map_err(|e| e.to_string())?;
    takumi_vid_dl::startup::run(
        &sink,
        workspace,
        state,
        takumi_vid_dl::infra::http::client(),
    )
    .await
    .map_err(|e| e.to_string())?;
    let _ = app.emit("bootstrap-done", ());
    Ok(())
}

#[tauri::command]
async fn run_ytdlp(argv: Vec<String>) -> Result<(), String> {
    let app = APP_HANDLE.get().cloned().ok_or("app handle not set")?;
    let sink = TauriLineSink { app: app.clone() };
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = executable.parent().ok_or("no parent")?.to_path_buf();
    let detected = takumi_vid_dl::core::layout::detect().map_err(|e| e.to_string())?;
    let workspace =
        takumi_vid_dl::infra::workspace::discover(&root, detected).map_err(|e| e.to_string())?;
    let request = takumi_vid_dl::video::DownloadRequest {
        argv: argv.into_iter().map(std::ffi::OsString::from).collect(),
        wants_js_default: true,
        wants_ffmpeg_default: true,
        wants_encoding_default: true,
    };
    takumi_vid_dl::video::execute(&request, &workspace, &sink)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn select_folder() -> Result<Option<String>, String> {
    let app = APP_HANDLE.get().cloned().ok_or("app handle not set")?;
    let folder = app.dialog().file().blocking_pick_folder();
    match folder {
        Some(fp) => Ok(Some(fp.to_string())),
        None => Ok(None),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            bootstrap,
            run_ytdlp,
            fetch_ytdlp_help,
            load_templates,
            select_folder
        ])
        .setup(|app| {
            let _ = APP_HANDLE.set(app.handle().clone());
            app.handle().plugin(tauri_plugin_dialog::init())?;
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
