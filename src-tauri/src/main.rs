//! Tauri commands wrapping `socialdl`. Skeleton.

use std::process::Command;

#[tauri::command]
fn doctor() -> Result<String, String> {
    let out = Command::new("socialdl").arg("--doctor").output().map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr))
}

#[tauri::command]
fn info(url: String) -> Result<String, String> {
    let out = Command::new("socialdl").args(["--info", &url]).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

#[tauri::command]
fn download(
    url: String,
    output_dir: String,
    audio_only: bool,
    photos_only: bool,
    no_playlist: bool,
    cookies: Option<String>,
    cookies_from_browser: Option<String>,
) -> Result<String, String> {
    let mut args: Vec<String> = vec![url, "-o".into(), output_dir];
    if audio_only { args.push("--audio-only".into()); }
    if photos_only { args.push("--photos-only".into()); }
    if no_playlist { args.push("--no-playlist".into()); } else { args.push("--yes-playlist".into()); }
    if let Some(c) = cookies { if !c.is_empty() { args.push("--cookies".into()); args.push(c); } }
    if let Some(b) = cookies_from_browser { if !b.is_empty() { args.push("--cookies-from-browser".into()); args.push(b); } }
    args.push("--json".into());

    let out = Command::new("socialdl").args(&args).output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() {
        return Err(format!("{}\n{}", stdout, String::from_utf8_lossy(&out.stderr)));
    }
    Ok(stdout)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![doctor, info, download])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
