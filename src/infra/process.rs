use std::path::Path;

use anyhow::{Context, Result};
use tokio::process::Command;

use crate::core::layout::{Platform, RuntimePaths};
use crate::core::versions::{process_output, tool_paths, Tool, VersionLine};

async fn run_version(tool: Tool, path: &Path) -> Result<String> {
    let output = Command::new(path)
        .args(tool.args())
        .output()
        .await
        .with_context(|| format!("cannot start {}", path.display()))?;
    process_output(tool, output)
}

pub async fn check_all(runtime: &RuntimePaths, platform: Platform) -> Result<Vec<VersionLine>> {
    let mut results = Vec::new();
    for (tool, path) in tool_paths(runtime, platform) {
        let text = run_version(tool, &path).await?;
        results.push(VersionLine { tool, text });
    }
    Ok(results)
}
