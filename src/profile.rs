//! The profile namespace is owned by the desktop, never supplied by site code.
use browser_shell::{Result, nav::allowed};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use url::Url;
use waypoint_storage::{Batch, Op, Storage, Web};
const HOST: &str = "https://profile.waypoint.invalid/";
const NAME: &str = "desktop.v1";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Link {
    pub title: String,
    pub url: String,
}
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub scripts: bool,
    pub media_enabled: bool,
    pub media_muted: bool,
    pub volume: u8,
    pub quiet_sites: Vec<String>,
    pub blocked_media: Vec<String>,
    pub show_images: bool,
    pub secure_links: bool,

    pub block_ads: bool,
    pub search: usize,
    pub accent: usize,
    pub glass: bool,
    pub wallpaper: usize,
    pub pictures: Vec<PathBuf>,
    pub daily: bool,
    pub shuffle_seed: u32,
    pub show_clock: bool,
    pub clock_24: bool,
    pub show_shortcuts: bool,
    pub news: bool,
    pub topic: usize,
    pub zoom: u16,
    pub shortcuts: Vec<Link>,
    pub pins: Vec<String>,
    pub keep_history: bool,
    pub bookmarks: Vec<Link>,
    pub history: Vec<Link>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            scripts: true,
            media_enabled: true,
            media_muted: false,
            volume: 70,
            quiet_sites: vec![],
            blocked_media: vec![],
            show_images: true,
            secure_links: false,

            block_ads: true,
            search: 0,
            accent: 0,
            glass: true,
            wallpaper: 0,
            pictures: vec![],
            daily: true,
            shuffle_seed: getrandom::u32().unwrap_or(0xab1e5eed).max(1),
            show_clock: true,
            clock_24: false,
            show_shortcuts: true,
            news: true,
            topic: 0,
            zoom: 100,
            pins: vec![],
            shortcuts: [
                ("YouTube", "https://www.youtube.com/"),
                ("GitHub", "https://github.com/"),
                ("Gmail", "https://mail.google.com/"),
                ("Wikipedia", "https://en.wikipedia.org/"),
                ("Reddit", "https://www.reddit.com/"),
                ("Field guide", "waypoint://start/guide"),
            ]
            .into_iter()
            .map(|(title, url)| Link {
                title: title.into(),
                url: url.into(),
            })
            .collect(),
            keep_history: true,
            bookmarks: vec![],
            history: vec![],
        }
    }
}
pub struct Profile {
    db: Option<Storage>,
    pub state: Settings,
    pub private: bool,
    pub notice: Option<String>,
}
#[cfg(windows)]
fn key_transform(input: &mut [u8], protect: bool) -> Result<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
    let data = CRYPT_INTEGER_BLOB {
        cbData: input.len().try_into().map_err(|_| "Large profile key")?,
        pbData: input.as_mut_ptr(),
    };
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    // SAFETY: valid input/output buffers are held for the synchronous call.
    // DPAPI allocates the result. Copy it into Rust and free it once.
    unsafe {
        let ok = if protect {
            CryptProtectData(
                &data,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &data,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 || out.pbData.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let bytes = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let v = bytes.to_vec();
        bytes.fill(0);
        LocalFree(out.pbData.cast());
        Ok(v)
    }
}
#[cfg(not(windows))]
fn key_transform(input: &mut [u8], _: bool) -> Result<Vec<u8>> {
    Ok(input.to_vec())
}

pub(crate) fn root() -> Result<PathBuf> {
    #[cfg(windows)]
    let home = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|s| PathBuf::from(s).join(".local/share")));
    Ok(home
        .filter(|p| p.is_absolute())
        .ok_or("No profile folder")?
        .join("Waypoint")
        .join("Profile"))
}
fn open_dir(dir: &Path) -> Result<Storage> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join("device.key");
    let vault = dir.join("desktop.redb");
    if !path.try_exists().map_err(|e| e.to_string())? {
        if vault.exists() {
            return Err("Missing profile key".into());
        }
        let mut secret = [0; 32];
        getrandom::fill(&mut secret).map_err(|e| e.to_string())?;
        let protected = key_transform(&mut secret, true)?;
        secret.fill(0);
        use std::io::Write;
        let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
        tmp.write_all(&protected)
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        tmp.persist_noclobber(&path).map_err(|e| e.to_string())?;
    }
    let mut bytes = fs::read(path).map_err(|e| e.to_string())?;
    let mut key = key_transform(&mut bytes, false)?;
    if key.len() != 32 {
        return Err("Invalid profile key".into());
    }
    let db = Storage::open(vault, &key).map_err(|e| e.to_string());
    key.fill(0);
    db
}
impl Profile {
    fn load(mut db: Storage, private: bool) -> Result<Self> {
        let result = db
            .apply(Batch::new(
                HOST,
                vec![Op::Local {
                    action: Web::Get(NAME.into()),
                }],
            ))
            .map_err(|e| e.to_string())?;
        let mut state: Settings = if let Some(s) = result.results[0].as_str() {
            serde_json::from_str(s).map_err(|e| e.to_string())?
        } else {
            Settings::default()
        };
        state.search = state.search.min(2);
        state.accent = state.accent.min(3);
        state.topic = state.topic.min(crate::start::TOPICS.len() - 1);
        state.volume = state.volume.min(100);
        state.quiet_sites.truncate(128);
        state.blocked_media.truncate(128);
        state.zoom = state.zoom.clamp(50, 200);
        state.pictures.truncate(24);
        state.pins.truncate(10);
        state.shortcuts.truncate(12);
        state.wallpaper = state.wallpaper.min(state.pictures.len() + 2);
        Ok(Self {
            db: Some(db),
            state,
            private,
            notice: None,
        })
    }
    pub fn new(private: bool) -> Self {
        let opened = if private {
            Storage::private().map_err(|e| e.to_string())
        } else {
            root().and_then(|p| open_dir(&p))
        };
        opened
            .and_then(|db| Self::load(db, private))
            .unwrap_or_else(|e| Self {
                db: None,
                state: Settings::default(),
                private: true,
                notice: Some(format!(
                    "Profile unavailable. This window uses temporary data. {e}"
                )),
            })
    }
    pub fn save(&mut self) {
        let Some(db) = self.db.as_mut() else { return };
        let result = serde_json::to_string(&self.state)
            .map_err(|e| e.to_string())
            .and_then(|v| {
                db.apply(Batch::new(
                    HOST,
                    vec![Op::Local {
                        action: Web::Set(NAME.into(), v),
                    }],
                ))
                .map_err(|e| e.to_string())
            });
        if let Err(e) = result {
            self.notice = Some(format!("Changes are temporary. Could not save • {e}"))
        }
    }
    pub fn record(&mut self, url: &Url, title: &str, bookmark: bool) {
        if allowed(url).is_err()
            || (!bookmark
                && (self.private || !self.state.keep_history || url.scheme() == "waypoint"))
        {
            return;
        }
        let list = if bookmark {
            &mut self.state.bookmarks
        } else {
            &mut self.state.history
        };
        let exists = list.iter().any(|v| v.url == url.as_str());
        list.retain(|v| v.url != url.as_str());
        if !bookmark || !exists {
            if bookmark && list.len() >= 150 {
                self.notice = Some("Bookmark limit reached".into());
                return;
            }
            list.insert(
                0,
                Link {
                    title: title.chars().take(160).collect(),
                    url: url.to_string(),
                },
            );
            list.truncate(200);
        }
        self.save()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_profiles_keep_their_preferences() {
        let p: Settings = serde_json::from_str(
            r#"{"scripts":false,"keep_history":false,"bookmarks":[],"history":[]}"#,
        )
        .unwrap();
        assert!(!p.scripts && !p.keep_history);
        assert!(p.block_ads && p.glass && !p.shortcuts.is_empty());
    }
    #[test]
    fn reopen_and_clear() {
        let temp = tempfile::tempdir().unwrap();
        let url = Url::parse("https://example.com/page").unwrap();
        let open = || Profile::load(open_dir(temp.path()).unwrap(), false).unwrap();
        {
            let mut p = open();
            p.record(&url, "Example", true);
            p.record(&url, "Example", false);
            p.state.scripts = false;
            p.state.news = false;
            p.state.block_ads = false;
            p.state.accent = 2;
            p.state.daily = true;
            p.state.pictures.push("photo.jpg".into());
            p.state.pins.push(url.to_string());
            p.state.shortcuts.clear();
            p.save();
            assert!(p.notice.is_none())
        }
        {
            let mut p = open();
            assert_eq!(p.state.bookmarks.len(), 1);
            assert_eq!(p.state.history.len(), 1);
            assert!(!p.state.scripts);
            assert!(p.state.daily && !p.state.news && !p.state.block_ads);
            assert_eq!(p.state.accent, 2);
            assert_eq!(p.state.pins, vec![url.to_string()]);
            assert_eq!(p.state.pictures, vec![PathBuf::from("photo.jpg")]);
            assert!(p.state.shortcuts.is_empty());
            p.record(&url, "Example", true);
            p.state.history.clear();
            p.save()
        }
        let p = open();
        assert!(p.state.history.is_empty() && p.state.bookmarks.is_empty());
    }
    #[test]
    fn private_has_no_history() {
        let mut p = Profile::new(true);
        p.record(
            &Url::parse("https://example.com/").unwrap(),
            "example",
            false,
        );
        assert!(p.state.history.is_empty());
        assert!(p.notice.is_none())
    }
}
