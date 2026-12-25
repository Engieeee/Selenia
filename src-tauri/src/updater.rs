use serde::Deserialize;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::ZipArchive;

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

pub async fn download_latest_xray(bin_dir: &Path) -> Result<String, String> {
    fs::create_dir_all(bin_dir).map_err(|e| format!("Failed to create bin dir: {}", e))?;

    let client = reqwest::Client::builder()
        .user_agent("Selenia/1.0.0")
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;

    let release: GithubRelease = client
        .get("https://api.github.com/repos/XTLS/Xray-core/releases/latest")
        .send()
        .await
        .map_err(|e| format!("Не удалось связаться с GitHub: {}", e))?
        .error_for_status()
        .map_err(|e| format!("GitHub API ошибка: {}", e))?
        .json()
        .await
        .map_err(|e| format!("Ошибка разбора ответа GitHub: {}", e))?;

    let asset = release
        .assets
        .iter()
        .find(|a| a.name == "Xray-windows-64.zip")
        .ok_or_else(|| "Архив Xray-windows-64.zip не найден в последнем релизе".to_string())?;

    let bytes = client
        .get(&asset.browser_download_url)
        .send()
        .await
        .map_err(|e| format!("Ошибка скачивания Xray-core: {}", e))?
        .error_for_status()
        .map_err(|e| format!("Ошибка HTTP при скачивании: {}", e))?
        .bytes()
        .await
        .map_err(|e| format!("Ошибка чтения архива: {}", e))?;

    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|e| format!("Повреждённый ZIP: {}", e))?;

    let wanted = ["xray.exe", "geoip.dat", "geosite.dat", "wintun.dll"];
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        let file_name = Path::new(&name)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if wanted.contains(&file_name) {
            let dest = bin_dir.join(file_name);
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            let mut out = File::create(&dest).map_err(|e| format!("Не удалось записать {}: {}", file_name, e))?;
            out.write_all(&buf).map_err(|e| e.to_string())?;
        }
    }

    Ok(release.tag_name)
}
