pub mod app;
pub mod core;
pub mod infra;
pub mod startup;
pub mod ui;
pub mod video;

use crate::core::progress::ProgressEvent;
use crate::infra::workspace;
use serde::Serialize;
use std::sync::OnceLock;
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

impl crate::core::output::LineSink for TauriLineSink {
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

impl crate::core::progress::EventSink for TauriEventSink {
    fn emit(&self, event: ProgressEvent) {
        let _ = self.app.emit("progress", event);
    }
}

/// 実行ファイル位置から workspace を解決する単一経路。
/// Tauri コマンドは直接 `discover` せず本関数を使う。
fn resolve_workspace() -> Result<crate::infra::workspace::Workspace, String> {
    crate::infra::workspace::discover_from_exe().map_err(|e| e.to_string())
}

fn app_handle() -> Result<AppHandle, String> {
    APP_HANDLE.get().cloned().ok_or("app handle not set".into())
}

fn prepare_bootstrap() -> Result<
    (
        TauriEventSink,
        crate::infra::workspace::Workspace,
        crate::core::state::State,
        AppHandle,
    ),
    String,
> {
    let app = app_handle()?;
    let sink = TauriEventSink { app: app.clone() };
    let workspace = resolve_workspace()?;
    let state = workspace::load(&workspace.state_path).map_err(|e| e.to_string())?;
    Ok((sink, workspace, state, app))
}

fn prepare_run() -> Result<(TauriLineSink, crate::infra::workspace::Workspace), String> {
    let app = app_handle()?;
    let sink = TauriLineSink { app };
    let workspace = resolve_workspace()?;
    Ok((sink, workspace))
}

fn ensure_templates(path: &std::path::Path) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let sample = concat!(
        "you can add template at .takumi-vid-dl/templates.txt \n",
        "# you can add coment like this.\n",
        "--no-playlist -f best -o \"%(title)s.%(ext)s\"\n",
        "-f \"bv*+ba/b\" -o \"%(title).200B [%(id)s].%(ext)s\" --no-continue --sleep-requests 2 --sleep-interval 3 --max-sleep-interval 8 --remux-video mp4/mkv --embed-metadata --embed-thumbnail --convert-thumbnails png\n",
    );
    std::fs::write(path, sample).map_err(|e| e.to_string())
}

#[tauri::command]
async fn fetch_ytdlp_help() -> Result<Vec<crate::core::help::OptionEntry>, String> {
    let workspace = resolve_workspace()?;
    let path = workspace.paths.ytdlp_exe(workspace.platform);
    let text = crate::core::help::fetch_help(&path).map_err(|e| e.to_string())?;
    Ok(crate::core::help::parse_help(&text))
}

#[tauri::command]
async fn load_templates() -> Result<Vec<String>, String> {
    let workspace = resolve_workspace()?;
    let path = workspace.app_root.join("templates.txt");
    ensure_templates(&path)?;
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let lines: Vec<String> = text
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    Ok(lines)
}

#[tauri::command]
async fn template_path() -> Result<String, String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = executable.parent().ok_or("no parent")?;
    Ok(root
        .join(".takumi-vid-dl")
        .join("templates.txt")
        .to_string_lossy()
        .into_owned())
}

#[tauri::command]
async fn bootstrap() -> Result<(), String> {
    let (sink, workspace, state, app) = prepare_bootstrap()?;
    crate::startup::run(&sink, workspace, state, crate::infra::http::client())
        .await
        .map_err(|e| e.to_string())?;
    let _ = app.emit("bootstrap-done", ());
    Ok(())
}

#[tauri::command]
async fn run_ytdlp(argv: Vec<String>) -> Result<(), String> {
    let (sink, workspace) = prepare_run()?;
    let request =
        crate::video::DownloadRequest::from_argv(argv.into_iter().map(std::ffi::OsString::from));
    crate::video::execute(&request, &workspace, &sink)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// 実行時と同じ argv 生成ロジックで、実際に起動するコマンドを表示用文字列にする。
/// 副作用なしの `from_exe` でパスのみを解決する（mkdirしない）。
#[tauri::command]
async fn preview_ytdlp_command(argv: Vec<String>) -> Result<String, String> {
    let workspace = crate::infra::workspace::from_exe().map_err(|e| e.to_string())?;
    let request =
        crate::video::DownloadRequest::from_argv(argv.into_iter().map(std::ffi::OsString::from));
    let effective = crate::video::ytdlp_argv(&request, &workspace.paths, &workspace.task_temp_root);
    let exe = workspace.paths.ytdlp_exe(workspace.platform);
    Ok(crate::video::command_display(&exe, &effective))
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
            bootstrap,
            run_ytdlp,
            preview_ytdlp_command,
            fetch_ytdlp_help,
            load_templates,
            template_path,
            select_folder
        ])
        .setup(|app| {
            let _ = APP_HANDLE.set(app.handle().clone());
            app.handle().plugin(tauri_plugin_dialog::init())?;
            app.handle().plugin(tauri_plugin_opener::init())?;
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
