use anyhow::{Result, anyhow};
use serde::Deserialize;

use crate::core::layout;
use crate::infra::http;

#[derive(Clone, Debug, Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub published_at: String,
    pub assets: Vec<Asset>,
}

pub async fn fetch(client: &reqwest::Client, url: &str) -> Result<Release> {
    http::fetch_json(url, client).await
}

pub fn asset_url<'a>(release: &'a Release, name: &str) -> Result<&'a str> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .map(|asset| asset.browser_download_url.as_str())
        .ok_or_else(|| anyhow!("asset not found in release: {name}"))
}

pub fn select_asset(release: &Release, platform: layout::Platform) -> Result<Asset> {
    let name = layout::ytdlp_asset(platform);
    release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .cloned()
        .ok_or_else(|| anyhow!("yt-dlp asset not found: {name}"))
}
