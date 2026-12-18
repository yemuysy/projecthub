#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod versions;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
type R<T> = Result<T, &'static str>;
fn cmd(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c
}
fn folder() -> R<PathBuf> {
    let p = dirs::data_local_dir().ok_or("config")?.join("ProjectHub");
    fs::create_dir_all(&p).map_err(|_| "config")?;
    Ok(p)
}
fn save<T: serde::Serialize>(items: &T) -> R<()> {
    let dir = folder()?;
    let mut file = tempfile::NamedTempFile::new_in(&dir).map_err(|_| "config")?;
    serde_json::to_writer(&mut file, items).map_err(|_| "config")?;
    file.persist(dir.join("settings.json"))
        .map_err(|_| "config")?;
    Ok(())
}
fn load<T: serde::de::DeserializeOwned + Default>() -> R<T> {
    let f = folder()?.join("settings.json");
    if !f.exists() {
        return Ok(T::default());
    }
    serde_json::from_slice(&fs::read(f).map_err(|_| "config")?).map_err(|_| "config")
}
fn id(v: &Value) -> R<usize> {
    v["id"].as_u64().map(|i| i as usize).ok_or("missing")
}
fn open_path(path: &str) -> R<Value> {
    #[cfg(windows)]
    let mut c = cmd("explorer.exe");
    #[cfg(target_os = "linux")]
    let mut c = cmd("xdg-open");
    #[cfg(target_os = "macos")]
    let mut c = cmd("open");
    c.arg(path).spawn().map_err(|_| "openError")?;
    Ok(Value::Null)
}
#[tauri::command]
async fn call(op: String, data: Value) -> R<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        let _lock = LOCK
            .get_or_init(|| Mutex::new(()))
            .try_lock()
            .map_err(|_| "busy")?;
        dispatch(&op, &data)
    })
    .await
    .map_err(|_| "failed")?
}
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            versions::release_info,
            versions::release_task,
            call
        ])
        .run(tauri::generate_context!())
        .expect("ProjectHub failed to start / 启动失败")
}
use projecthub::{wsl_active, Project};
fn cloud(path: &str) -> R<Value> {
    let url = format!("https://api.github.com/repos/{path}");
    let output = cmd("curl")
        .args([
            "-q",
            "-fsS",
            "--max-time",
            "12",
            "--proto",
            "=https",
            "--max-filesize",
            "1500000",
            &url,
        ])
        .output()
        .map_err(|_| "network")?;
    if !output.status.success() {
        return Err("network");
    }
    serde_json::from_slice(&output.stdout).map_err(|_| "network")
}
fn dispatch(op: &str, data: &Value) -> R<Value> {
    let mut items: Vec<Project> = load()?;
    match op {
        "add" => {
            let Some(path) = rfd::FileDialog::new().pick_folder() else {
                return Ok(Value::Null);
            };
            let p = Project {
                path: dunce::canonicalize(path)
                    .map_err(|_| "missing")?
                    .display()
                    .to_string(),
                wsl: false,
            };
            if !p.valid() {
                return Err("git");
            }
            if !items.contains(&p) {
                items.push(p);
                save(&items)?
            }
        }
        "wsl" => {
            if !cfg!(windows) {
                return Err("platform");
            }
            let o = cmd("wsl.exe")
                .args([
                    "-d",
                    "Ubuntu",
                    "--cd",
                    "/root/workspace",
                    "--exec",
                    "find",
                    ".",
                    "-maxdepth",
                    "4",
                    "-name",
                    ".git",
                    "-prune",
                    "-print0",
                ])
                .output()
                .map_err(|_| "missing")?;
            if !o.status.success() {
                return Err("missing");
            }
            for s in String::from_utf8_lossy(&o.stdout).split('\0') {
                if let Some(rel) = s.strip_prefix("./").and_then(|x| x.strip_suffix("/.git")) {
                    let p = Project {
                        path: format!("/root/workspace/{rel}"),
                        wsl: true,
                    };
                    if p.valid() && !items.contains(&p) {
                        items.push(p)
                    }
                }
            }
            save(&items)?;
        }
        "list" => (),
        other => {
            let i = id(data)?;
            let p = items.get(i).ok_or("missing")?;
            if other == "forget" {
                items.remove(i);
                save(&items)?;
                return Ok(Value::Null);
            }
            if !p.valid() {
                return Err("missing");
            }
            if p.wsl && !wsl_active() {
                return Err("stopped");
            }
            let name = if p.wsl {
                format!(r"\\wsl.localhost\Ubuntu{}", p.path.replace('/', r"\"))
            } else {
                p.path.clone()
            };
            match other {
                "open" => return open_path(&name),
                "terminal" => {
                    #[cfg(windows)]
                    {
                        let mut c = cmd("wt.exe");
                        if p.wsl {
                            c.args(["wsl.exe", "-d", "Ubuntu", "--cd", &p.path]);
                        } else {
                            c.args(["-d", &p.path]);
                        }
                        c.spawn().map_err(|_| "openError")?;
                    }
                    #[cfg(target_os = "linux")]
                    cmd("x-terminal-emulator")
                        .current_dir(Path::new(&name))
                        .spawn()
                        .map_err(|_| "openError")?;
                    #[cfg(target_os = "macos")]
                    cmd("open")
                        .args(["-a", "Terminal", &name])
                        .spawn()
                        .map_err(|_| "openError")?;
                    return Ok(Value::Null);
                }
                "editor" => {
                    #[cfg(windows)]
                    let editors = vec![
                        std::env::current_exe()
                            .map_err(|_| "openError")?
                            .parent()
                            .and_then(Path::parent)
                            .ok_or("openError")?
                            .join("VSCodium/VSCodium.exe"),
                        PathBuf::from("codium.exe"),
                        PathBuf::from("code.exe"),
                    ];
                    #[cfg(not(windows))]
                    let editors = vec![PathBuf::from("codium"), PathBuf::from("code")];
                    for editor in editors {
                        if Command::new(editor).arg(&name).spawn().is_ok() {
                            return Ok(Value::Null);
                        }
                    }
                    return Err("openError");
                }
                "cloud" | "repo" => {
                    let meta = p.inspect(i, true);
                    let slug = meta["slug"].as_str().ok_or("git")?;
                    if other == "repo" {
                        return open_path(&format!("https://github.com/{slug}"));
                    }
                    let runs = cloud(&format!("{slug}/actions/runs?per_page=1"))?;
                    let release = cloud(&format!("{slug}/releases?per_page=1"))?;
                    let latest = &runs["workflow_runs"][0];
                    return Ok(
                        json!({"status":latest["conclusion"].as_str().or(latest["status"].as_str()),"version":release[0]["tag_name"]}),
                    );
                }
                _ => return Err("failed"),
            }
        }
    }
    let running = wsl_active();
    Ok(json!(items
        .iter()
        .enumerate()
        .map(|(i, p)| p.inspect(i, running))
        .collect::<Vec<_>>()))
}
