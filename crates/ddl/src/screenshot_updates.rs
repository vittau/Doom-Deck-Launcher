//! Optional catalog artwork. Only decoded pixels cross into the UI. Paths and
//! URLs are derived locally, never taken from a remote manifest.
use crate::{AppWindow, screenshots::SCREENSHOT_HASHES, services::Snapshot};
use ddl_core::{
    catalog::{self, HttpsRemoteFetch, Recipe, RemoteFetch},
    downloads::{CancellationToken, HostAllowlist, Sha256},
};
use slint::{ComponentHandle, Rgb8Pixel, SharedPixelBuffer};
use std::{
    collections::BTreeMap,
    fs,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

const ROOT: &str = "https://raw.githubusercontent.com/vittau/Doom-Deck-Launcher";
const INDEX_LIMIT: u64 = 256 * 1024;
const MAX_IMAGES: usize = 256;
const MAX_REQUESTS: usize = 64;
type Pixels = SharedPixelBuffer<Rgb8Pixel>;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    schema: u32,
    serial: u64,
    commit: String,
    images: BTreeMap<String, String>,
}

pub(crate) struct Batch {
    pub serial: u64,
    pub commit: String,
    pub assets: Vec<String>,
}

pub(crate) fn asset(recipe: &Recipe) -> Option<&str> {
    let asset = recipe.screenshots.first()?.asset.as_str();
    let (id, file) = asset.split_once('/')?;
    let safe = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    };
    (id == recipe.id
        && safe(id)
        && catalog::accepted_asset_extension(file)
        && file.rsplit_once('.').is_some_and(|(stem, _)| safe(stem)))
    .then_some(asset)
}

fn read(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() > limit {
        return None;
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

fn store(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

fn decode(bytes: &[u8], expected: Sha256) -> Option<Pixels> {
    if bytes.len() as u64 > catalog::MAX_SCREENSHOT_BYTES || Sha256::of(bytes) != expected {
        return None;
    }
    let (catalog::ImageFormat::Jpeg, w, h) = catalog::image_info(bytes).ok()? else {
        return None;
    };
    if !(catalog::MIN_SCREENSHOT_WIDTH..=catalog::MAX_SCREENSHOT_WIDTH).contains(&w)
        || !(catalog::MIN_SCREENSHOT_HEIGHT..=catalog::MAX_SCREENSHOT_HEIGHT).contains(&h)
    {
        return None;
    }
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Jpeg);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(w);
    limits.max_image_height = Some(h);
    limits.max_alloc = Some(16 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    if image.width() != w || image.height() != h {
        return None;
    }
    // At most 270 KiB per decoded cover even for a full Deck-sized JPEG.
    let rgb = image.thumbnail(384, 240).into_rgb8();
    Some(Pixels::clone_from_slice(
        rgb.as_raw(),
        rgb.width(),
        rgb.height(),
    ))
}

impl Batch {
    pub fn run(
        &self,
        cache: &Path,
        online: bool,
        cancel: &CancellationToken,
        emit: impl FnMut(String, Pixels),
    ) {
        if self.commit.len() != 40 || !self.commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return;
        }
        let dir = cache.join("screenshots-v1");
        if fs::create_dir_all(&dir).is_err() || !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return;
        }
        // Unverified downloads live only in a private staging directory.
        let staging = online.then(|| tempfile::tempdir_in(&dir).ok()).flatten();
        let mut fetch = staging.as_ref().map(|d| HttpsRemoteFetch::new(d.path()));
        self.load(
            &dir,
            fetch.as_mut().map(|f| f as &mut dyn RemoteFetch),
            cancel,
            emit,
        );
    }

    fn load(
        &self,
        dir: &Path,
        mut fetch: Option<&mut dyn RemoteFetch>,
        cancel: &CancellationToken,
        mut emit: impl FnMut(String, Pixels),
    ) {
        let hosts = HostAllowlist::new(["raw.githubusercontent.com"]);
        let index_path = dir.join(format!("{}.json", self.commit));
        let parse = |bytes: &[u8]| -> Option<Index> {
            if bytes.len() as u64 > INDEX_LIMIT {
                return None;
            }
            let index: Index = serde_json::from_slice(bytes).ok()?;
            (index.schema == 1 && index.serial == self.serial && index.commit == self.commit)
                .then_some(index)
        };
        let index = read(&index_path, INDEX_LIMIT)
            .and_then(|bytes| parse(&bytes))
            .or_else(|| {
                let bytes = fetch
                    .as_mut()?
                    .fetch(
                        &format!("{ROOT}/catalog/screenshots.json"),
                        INDEX_LIMIT,
                        &hosts,
                    )
                    .ok()?;
                let index = parse(&bytes)?;
                let _ = store(&index_path, &bytes);
                Some(index)
            });
        let Some(index) = index else { return };
        let started = Instant::now();
        let mut attempts = 0;
        let mut shown = 0;
        for name in &self.assets {
            if cancel.is_cancelled() || shown >= MAX_IMAGES {
                break;
            }
            let Some(hash) = index.images.get(name).and_then(|h| Sha256::parse_hex(h)) else {
                continue;
            };
            if SCREENSHOT_HASHES
                .iter()
                .any(|(asset, digest)| *asset == name && digest == hash.as_bytes())
            {
                continue;
            }
            let path = dir.join(hash.to_hex());
            let pixels = read(&path, catalog::MAX_SCREENSHOT_BYTES)
                .and_then(|bytes| decode(&bytes, hash))
                .or_else(|| {
                    if attempts >= MAX_REQUESTS || started.elapsed() > Duration::from_secs(45) {
                        return None;
                    }
                    let remote = fetch.as_mut()?;
                    attempts += 1;
                    let url = format!("{ROOT}/{}/{}/{name}", self.commit, catalog::SCREENSHOTS_DIR);
                    let bytes = remote
                        .fetch(&url, catalog::MAX_SCREENSHOT_BYTES, &hosts)
                        .ok()?;
                    let pixels = decode(&bytes, hash)?;
                    if let Err(error) = store(&path, &bytes) {
                        tracing::warn!(%error, "could not cache screenshot");
                    }
                    Some(pixels)
                });
            if let Some(pixels) = pixels {
                shown += 1;
                emit(name.clone(), pixels);
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct Gallery {
    serial: Option<u64>,
    images: BTreeMap<String, slint::Image>,
    rx: Option<Receiver<(String, Pixels)>>,
    cancel: CancellationToken,
}

impl Gallery {
    pub fn refresh(
        &mut self,
        ui: &AppWindow,
        snapshot: &Snapshot,
        cache: PathBuf,
        manual: bool,
        production: bool,
    ) {
        let info = &snapshot.catalog;
        if self.serial == Some(info.serial) && !manual {
            return;
        }
        self.cancel.cancel();
        self.rx = None;
        if self.serial != Some(info.serial) {
            self.images.clear();
            self.serial = Some(info.serial);
        }
        if !info.updated {
            return;
        }
        let batch = Batch {
            serial: info.serial,
            commit: info.source_commit.clone(),
            assets: snapshot
                .items
                .iter()
                .filter_map(|i| asset(&i.recipe))
                .filter(|a| !self.images.contains_key(*a))
                .map(str::to_owned)
                .collect(),
        };
        let online = production && (manual || info.auto_update);
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.cancel = CancellationToken::new();
        let cancel = self.cancel.clone();
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            batch.run(&cache, online, &cancel, |name, pixels| {
                if tx.send((name, pixels)).is_ok() {
                    let _ = weak.upgrade_in_event_loop(|ui| ui.invoke_services_ready());
                }
            });
        });
    }

    pub fn drain(&mut self) {
        if let Some(rx) = &self.rx {
            for (name, pixels) in rx.try_iter() {
                self.images.insert(name, slint::Image::from_rgb8(pixels));
            }
        }
    }

    pub fn get(&self, recipe: &Recipe) -> Option<&slint::Image> {
        self.images.get(asset(recipe)?)
    }
}

impl Drop for Gallery {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const JPEG: &[u8] = include_bytes!("../ui/assets/screenshots/sigil/02.jpg");

    struct Fake {
        requests: Vec<String>,
        index: Vec<u8>,
    }

    impl RemoteFetch for Fake {
        fn fetch(&mut self, url: &str, max: u64, hosts: &HostAllowlist) -> Result<Vec<u8>, String> {
            assert_eq!(hosts.hosts(), &["raw.githubusercontent.com"]);
            self.requests.push(url.into());
            if url.ends_with("/screenshots.json") {
                assert_eq!(max, INDEX_LIMIT);
                Ok(self.index.clone())
            } else {
                assert_eq!(max, catalog::MAX_SCREENSHOT_BYTES);
                Ok(JPEG.into())
            }
        }
    }

    #[test]
    fn replacement_and_new_cover_reuse_verified_cache_and_ignore_embedded_match() {
        let temp = tempfile::tempdir().unwrap();
        let hash = Sha256::of(JPEG).to_hex();
        let batch = Batch {
            serial: 7,
            commit: "a".repeat(40),
            assets: vec![
                "sigil/01.jpg".into(),
                "sigil/02.jpg".into(),
                "new/01.jpg".into(),
            ],
        };
        let mut fake = Fake {
            requests: vec![],
            index: serde_json::to_vec(&serde_json::json!({
                "schema": 1, "serial": 7, "commit": batch.commit,
                "images": {"sigil/01.jpg":hash,"sigil/02.jpg":hash,"new/01.jpg":hash}
            }))
            .unwrap(),
        };
        let cancel = CancellationToken::new();
        let mut seen = vec![];
        batch.load(temp.path(), Some(&mut fake), &cancel, |name, _| {
            seen.push(name)
        });
        assert_eq!(seen, ["sigil/01.jpg", "new/01.jpg"]);
        assert_eq!(
            fake.requests,
            [
                format!("{ROOT}/catalog/screenshots.json"),
                format!(
                    "{ROOT}/{}/crates/ddl/ui/assets/screenshots/sigil/01.jpg",
                    batch.commit
                )
            ]
        );
        let mut offline = vec![];
        batch.load(temp.path(), None, &cancel, |name, _| offline.push(name));
        assert_eq!(seen, offline);
        fs::write(temp.path().join(&hash), b"corrupt").unwrap();
        batch.load(temp.path(), None, &cancel, |_, _| panic!("corrupt cache"));
        batch.load(temp.path(), Some(&mut fake), &cancel, |_, _| {});
        assert_eq!(fake.requests.len(), 3);
        assert_eq!(fs::read(temp.path().join(hash)).unwrap(), JPEG);
    }

    #[test]
    fn reject_mixed_publications_unsafe_names_and_invalid_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let batch = Batch {
            serial: 7,
            commit: "a".repeat(40),
            assets: vec!["sigil/01.jpg".into()],
        };
        for (serial, commit, hash) in [
            (6, "a", Sha256::of(JPEG)),
            (7, "b", Sha256::of(JPEG)),
            (7, "a", Sha256::of(b"wrong")),
        ] {
            let mut fake = Fake { requests: vec![], index: serde_json::to_vec(&serde_json::json!({
                "schema":1,"serial":serial,"commit":commit.repeat(40),"images":{"sigil/01.jpg":hash.to_hex()}
            })).unwrap() };
            batch.load(
                temp.path(),
                Some(&mut fake),
                &CancellationToken::new(),
                |_, _| panic!("unexpected image"),
            );
            assert_eq!(
                fake.requests.len(),
                if serial == 7 && commit == "a" { 2 } else { 1 }
            );
            assert!(!temp.path().join(hash.to_hex()).exists());
        }
        let mut recipe = catalog::Catalog::embedded()
            .recipe("sigil")
            .unwrap()
            .clone();
        for path in [
            "../01.jpg",
            "sigil/../01.jpg",
            "sigil/%2e.jpg",
            "other/01.jpg",
            "sigil/01.jpg?x.jpg",
        ] {
            recipe.screenshots[0].asset = path.into();
            assert!(asset(&recipe).is_none());
        }
        let oversized = vec![0; catalog::MAX_SCREENSHOT_BYTES as usize + 1];
        for invalid in [b"not jpeg".as_slice(), &JPEG[..20], &oversized] {
            assert!(decode(invalid, Sha256::of(invalid)).is_none());
        }
    }
}
