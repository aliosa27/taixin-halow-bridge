//! Latest GitHub release: the firmware .bin to flash, and whether a newer toolbox is out.

use crate::fwfile::FW_MAX;
use crate::work::{Msg, Out};
use serde_json::Value;
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

const API: &str = "https://api.github.com/repos/aliosa27/taixin-halow-bridge/releases/latest";

#[derive(Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String,
    /// Publication date, YYYY-MM-DD.
    pub date: String,
    pub page: String,
    pub firmware: Option<Asset>,
    /// The toolbox archive for this OS.
    pub toolbox: Option<Asset>,
}

impl Release {
    /// Published after this toolbox was built. Release builds are made the day of the release.
    pub fn toolbox_newer(&self) -> bool {
        self.toolbox.is_some() && self.date.as_str() > env!("TOOLBOX_BUILD_DATE")
    }
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .user_agent(concat!("taixin-toolbox/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// Name part of the toolbox archive built for `os` (std::env::consts::OS).
fn os_key(os: &str) -> &str {
    match os {
        "windows" => "-windows-",
        "macos" => "-macos-",
        _ => "-linux-",
    }
}

pub fn parse(v: &Value, os: &str) -> Result<Release, String> {
    let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let tag = s(v, "tag_name");
    if tag.is_empty() {
        return Err(v.get("message").and_then(Value::as_str).unwrap_or("no release found").to_string());
    }
    let assets: Vec<Asset> = v
        .get("assets")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|a| Asset {
                    name: s(a, "name"),
                    url: s(a, "browser_download_url"),
                    size: a.get("size").and_then(Value::as_u64).unwrap_or(0),
                })
                .collect()
        })
        .unwrap_or_default();
    let find = |f: &dyn Fn(&str) -> bool| assets.iter().find(|a| f(&a.name)).cloned();
    Ok(Release {
        date: s(v, "published_at").chars().take(10).collect(),
        page: s(v, "html_url"),
        firmware: find(&|n| n.starts_with("txw8301") && n.ends_with(".bin")),
        toolbox: find(&|n| n.starts_with("taixin-toolbox") && n.contains(os_key(os))),
        tag,
    })
}

pub fn latest() -> Result<Release, String> {
    let v: Value = agent()
        .get(API)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("cannot reach GitHub: {e}"))?
        .into_json()
        .map_err(|e| format!("bad reply from GitHub: {e}"))?;
    parse(&v, std::env::consts::OS)
}

/// The user's Downloads folder, else the temporary folder.
fn download_dir() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(|h| PathBuf::from(h).join("Downloads"))
        .filter(|d| d.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}

fn download(a: &Asset, dir: &std::path::Path) -> Result<PathBuf, String> {
    let resp = agent().get(&a.url).call().map_err(|e| format!("download failed: {e}"))?;
    let mut b = Vec::new();
    resp.into_reader()
        .take(FW_MAX as u64 + 1)
        .read_to_end(&mut b)
        .map_err(|e| format!("download failed: {e}"))?;
    if a.size != 0 && b.len() as u64 != a.size {
        return Err(format!("download incomplete: {} of {} bytes", b.len(), a.size));
    }
    // The name comes from the network: keep it to a plain file name.
    let name: String = a.name.chars().filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c)).collect();
    let path = dir.join(if name.ends_with(".bin") { name } else { "firmware.bin".into() });
    std::fs::write(&path, &b).map_err(|e| format!("cannot save {}: {e}", path.display()))?;
    Ok(path)
}

/// Checks the latest release; with `get_firmware`, also downloads its firmware .bin.
pub fn check(get_firmware: bool, out: Out) {
    let r = latest();
    let fw = r.as_ref().ok().and_then(|r| r.firmware.clone());
    out.send(Msg::Release(r));
    if get_firmware {
        let res = match fw {
            Some(a) => {
                out.log(format!("Downloading {} ...", a.name));
                download(&a, &download_dir())
            }
            None => Err("the latest release has no firmware .bin".into()),
        };
        out.send(Msg::FwDownloaded(res));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_assets() {
        let v: Value = serde_json::from_str(
            r#"{"tag_name":"2026.12.02","published_at":"2026-12-02T18:01:02Z","html_url":"https://x/r",
                "assets":[
                  {"name":"taixin-toolbox-linux-x86_64.tar.gz","browser_download_url":"u1","size":1},
                  {"name":"taixin-toolbox-macos-universal.tar.gz","browser_download_url":"u2","size":2},
                  {"name":"taixin-toolbox-windows-x86_64.zip","browser_download_url":"u3","size":3},
                  {"name":"txw8301_v2.4.1.3-47054_app-1_2026.12.2_.bin","browser_download_url":"u4","size":4}]}"#,
        )
        .unwrap();
        let r = parse(&v, "windows").unwrap();
        assert_eq!(r.tag, "2026.12.02");
        assert_eq!(r.date, "2026-12-02");
        assert_eq!(r.firmware.unwrap().url, "u4");
        assert_eq!(r.toolbox.unwrap().url, "u3");
        assert_eq!(parse(&v, "macos").unwrap().toolbox.unwrap().url, "u2");
        assert_eq!(parse(&v, "linux").unwrap().toolbox.unwrap().url, "u1");
    }

    #[test]
    fn no_release() {
        let v: Value = serde_json::from_str(r#"{"message":"Not Found"}"#).unwrap();
        assert_eq!(parse(&v, "linux").unwrap_err(), "Not Found");
    }
}

/// Downloads the real latest firmware into the temporary folder: `cargo test -- --ignored`.
#[cfg(test)]
#[test]
#[ignore]
fn download_latest_firmware() {
    let a = latest().unwrap().firmware.unwrap();
    let p = download(&a, &std::env::temp_dir()).unwrap();
    let b = std::fs::read(&p).unwrap();
    let f = crate::fwfile::parse(&b).unwrap();
    println!("{} -> {} {}", a.name, p.display(), f.version_str());
    std::fs::remove_file(p).unwrap();
}
