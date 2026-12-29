//! Characters for the New Tab page that people download: each is one package with her pictures, her
//! background by day and by night, and the colours of the page around her.
//!
//! The packages are files of our own repository (`characters/`), with a list of them in
//! `characters/index.json`. Nothing here runs by itself: the list is read when a person opens it, and
//! a package comes when they ask for it. A package is a JSON file that holds PNG pictures as text, so
//! there is nothing in it that could run. It must have the SHA-256 from the list, and every picture is
//! decoded once before anything is written.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::looks::{Backdrop, Look, STATES};

/// The package format this version reads.
const FORMAT: u32 = 1;
const MAX_LIST: u64 = 2 * 1024 * 1024;
const MAX_PACKAGE: u64 = 4 * 1024 * 1024;
const MAX_INFO: u64 = 16 * 1024;
/// Base64 text of the small picture in the list.
const MAX_PREVIEW: usize = 24 * 1024;
const MAX_LISTED: usize = 200;
const MAX_INSTALLED: usize = 60;
/// Sides of a background, which repeats over the page.
const TILE_SIDES: std::ops::RangeInclusive<u32> = 16..=1024;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Lower-case letters, digits and hyphens. It is also the name of a folder and a part of addresses.
pub fn is_valid_id(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && !id.starts_with('-')
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The name of a package in the repository: no folder, and nothing that has a meaning in an address.
fn is_file_name(name: &str) -> bool {
    name.len() <= 80
        && name.ends_with(".json")
        && !name.starts_with('.')
        && !name.contains("..")
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
}

/// The colours of the page around her, each `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Palette {
    pub background: String,
    pub text: String,
    pub soft: String,
    pub surface: String,
    pub line: String,
    pub accent: String,
}

impl Palette {
    fn is_valid(&self) -> bool {
        [&self.background, &self.text, &self.soft, &self.surface, &self.line, &self.accent]
            .into_iter()
            .all(|c| c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Colors {
    pub day: Palette,
    pub night: Palette,
}

/// One that is on this computer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Character {
    pub id: String,
    pub version: u32,
    pub look: Look,
    pub colors: Colors,
    /// Her place in the list when she was downloaded: they are shown in this order. What a package
    /// says does not count.
    #[serde(default = "last_place")]
    pub place: u32,
}

fn last_place() -> u32 {
    u32::MAX
}

impl Character {
    fn is_valid(&self) -> bool {
        is_valid_id(&self.id)
            && self.look.is_valid()
            && !self.look.name.is_empty()
            && self.colors.day.is_valid()
            && self.colors.night.is_valid()
    }
}

/// One line of the list in the repository.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Listed {
    pub id: String,
    pub name: String,
    pub version: u32,
    /// Its file in the same folder. A version never changes once it is out, so each has a file of its
    /// own: `sandrone-1-v2.S.json`, where `.S` says who made it.
    pub file: String,
    /// Size of the package in bytes.
    pub size: u64,
    pub sha256: String,
    /// A small PNG as base64 text.
    pub preview: String,
    /// Which line it is. New ones go to the end, so this never changes.
    #[serde(skip)]
    pub place: u32,
}

impl Listed {
    fn is_valid(&self) -> bool {
        is_valid_id(&self.id)
            && !self.name.is_empty()
            && is_file_name(&self.file)
            && self.size <= MAX_PACKAGE
            && self.sha256.len() == 64
            && self.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            && self.preview.len() <= MAX_PREVIEW
            && STANDARD.decode(&self.preview).is_ok_and(|png| png.starts_with(PNG_SIGNATURE))
    }
}

#[derive(Deserialize)]
struct List {
    format: u32,
    characters: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct Package {
    format: u32,
    #[serde(flatten)]
    character: Character,
    picture: String,
    day: String,
    night: String,
}

/// The pictures of a character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Picture,
    Day,
    Night,
}

impl Part {
    pub const ALL: [Self; 3] = [Self::Picture, Self::Day, Self::Night];

    pub fn name(self) -> &'static str {
        match self {
            Self::Picture => "picture",
            Self::Day => "day",
            Self::Night => "night",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.name() == name)
    }
}

/// Why something could not be done, as far as a person can use it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// No connection, or no answer.
    Offline,
    /// There is no list, or an empty one.
    Nothing,
    /// The file is not what the list says, or can't be saved.
    Failed,
}

impl Problem {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Offline => "newtab.charactersOffline",
            Self::Nothing => "newtab.charactersEmpty",
            Self::Failed => "newtab.charactersFailed",
        }
    }
}

// ---------------------------------------------------------------------------
// From the repository
// ---------------------------------------------------------------------------

/// `MB_CHARACTER_SERVER=http://127.0.0.1:…` replaces the repository in debug builds.
fn test_server() -> Option<String> {
    if cfg!(debug_assertions) { std::env::var("MB_CHARACTER_SERVER").ok() } else { None }
}

/// The folder with the list and the packages.
pub fn source() -> String {
    test_server().unwrap_or_else(|| {
        let files = crate::branding::REPOSITORY_URL.replacen("https://github.com", "https://raw.githubusercontent.com", 1);
        format!("{files}/main/characters")
    })
}

fn fetch(url: &str, limit: u64) -> Result<Vec<u8>, Problem> {
    let agent: ureq::Agent = crate::updater::agent_config(crate::branding::APP_VERSION)
        .https_only(test_server().is_none() && !cfg!(test))
        .timeout_connect(Some(Duration::from_secs(8)))
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .into();
    let mut answer = agent.get(url).call().map_err(|e| {
        tracing::warn!("characters: {}", crate::updater::format_transport_error(e));
        Problem::Offline
    })?;
    match answer.status().as_u16() {
        200 => {}
        404 => return Err(Problem::Nothing),
        status => {
            tracing::warn!("characters: HTTP status {status}");
            return Err(Problem::Offline);
        }
    }
    answer.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| {
        tracing::warn!("characters: could not read the answer: {e}");
        Problem::Offline
    })
}

/// The list. A line that this version can't read is left out, so that a newer kind of character does
/// not hide the others.
fn read_list(bytes: &[u8]) -> Result<Vec<Listed>, Problem> {
    let list: List = serde_json::from_slice(bytes).map_err(|_| Problem::Failed)?;
    if list.format != FORMAT {
        return Err(Problem::Failed);
    }
    let mut found: Vec<Listed> = Vec::new();
    for (place, line) in (0..).zip(list.characters.into_iter().take(MAX_LISTED)) {
        let Ok(mut one) = serde_json::from_value::<Listed>(line) else { continue };
        one.place = place;
        one.name = clean_name(&one.name);
        if one.is_valid() && !found.iter().any(|other| other.id == one.id) {
            found.push(one);
        }
    }
    if found.is_empty() { Err(Problem::Nothing) } else { Ok(found) }
}

pub fn fetch_list(source: &str) -> Result<Vec<Listed>, Problem> {
    read_list(&fetch(&format!("{source}/index.json"), MAX_LIST)?)
}

/// Download, check and save one. What was there before stays until everything is ready.
pub fn install(source: &str, listed: &Listed, dir: &Path) -> Result<(), Problem> {
    let bytes = fetch(&format!("{source}/{}", listed.file), MAX_PACKAGE).map_err(|p| match p {
        Problem::Nothing => Problem::Failed,
        other => other,
    })?;
    let (character, pictures) = unpack(&bytes, listed).ok_or_else(|| {
        tracing::warn!("characters: the package {} is not what the list says", listed.file);
        Problem::Failed
    })?;
    save(dir, &character, &pictures).map_err(|e| {
        tracing::warn!("characters: could not save {}: {e}", listed.id);
        Problem::Failed
    })
}

fn unpack(bytes: &[u8], listed: &Listed) -> Option<(Character, [Vec<u8>; 3])> {
    let sum: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
    if !sum.eq_ignore_ascii_case(&listed.sha256) {
        return None;
    }
    let package: Package = serde_json::from_slice(bytes).ok()?;
    let mut character = package.character;
    character.look.name = clean_name(&character.look.name);
    character.look.backdrop = Backdrop::Picture;
    character.place = listed.place;
    let expected = package.format == FORMAT && character.id == listed.id && character.version == listed.version;
    if !expected || !character.is_valid() {
        return None;
    }

    let [picture, day, night] = [&package.picture, &package.day, &package.night].map(|text| STANDARD.decode(text).ok());
    let (picture, day, night) = (picture?, day?, night?);
    let (width, height) = png_size(&picture)?;
    let (size, [_, _, w, h]) = (u32::from(character.look.size), character.look.patch.map(u32::from));
    // The portrait by day and by night, then the states of the changing part for each.
    if width != size * 2 || height < size + (2 * STATES).div_ceil(width / w) * h {
        return None;
    }
    for tile in [&day, &night] {
        let (width, height) = png_size(tile)?;
        if !TILE_SIDES.contains(&width) || !TILE_SIDES.contains(&height) {
            return None;
        }
    }
    Some((character, [picture, day, night]))
}

/// Width and height of a PNG file that can be decoded and is not huge.
fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut reader = image::ImageReader::with_format(io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1024);
    limits.max_image_height = Some(6 * 1024);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let picture = reader.decode().ok()?;
    Some((picture.width(), picture.height()))
}

fn clean_name(name: &str) -> String {
    name.trim().chars().filter(|c| !c.is_control()).take(24).collect()
}

// ---------------------------------------------------------------------------
// On this computer: one folder for each, `characters/<id>/`
// ---------------------------------------------------------------------------

fn file(dir: &Path, id: &str, part: Part) -> PathBuf {
    dir.join(id).join(format!("{}.png", part.name()))
}

fn save(dir: &Path, character: &Character, pictures: &[Vec<u8>; 3]) -> io::Result<()> {
    // An id has no dot, so these names are never those of a character.
    let (new, old) = (dir.join(format!(".new-{}", character.id)), dir.join(format!(".old-{}", character.id)));
    let place = dir.join(&character.id);
    for leftover in [&new, &old] {
        if leftover.exists() {
            fs::remove_dir_all(leftover)?;
        }
    }
    fs::create_dir_all(&new)?;
    for (part, bytes) in Part::ALL.into_iter().zip(pictures) {
        fs::write(new.join(format!("{}.png", part.name())), bytes)?;
    }
    fs::write(new.join("info.json"), serde_json::to_vec(character)?)?;
    if place.exists() {
        fs::rename(&place, &old)?;
    }
    if let Err(e) = fs::rename(&new, &place) {
        let _ = fs::rename(&old, &place);
        return Err(e);
    }
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

fn read_limited(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path).ok()?.take(limit + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

/// Those on this computer, in the order of the list. Reads only the small descriptions.
pub fn installed(dir: &Path) -> Vec<Character> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut found: Vec<Character> = entries
        .flatten()
        .filter_map(|entry| {
            let id = entry.file_name().into_string().ok().filter(|id| is_valid_id(id))?;
            let one: Character = serde_json::from_slice(&read_limited(&entry.path().join("info.json"), MAX_INFO)?).ok()?;
            let whole = one.id == id && one.is_valid() && Part::ALL.into_iter().all(|part| file(dir, &id, part).is_file());
            whole.then_some(one)
        })
        .take(MAX_INSTALLED)
        .collect();
    found.sort_by(|a, b| a.place.cmp(&b.place).then_with(|| a.id.cmp(&b.id)));
    found
}

/// A picture of one of them. Read from disk each time so that nothing stays in memory.
pub fn picture(dir: &Path, id: &str, part: Part) -> Option<Vec<u8>> {
    if !is_valid_id(id) {
        return None;
    }
    read_limited(&file(dir, id, part), MAX_PACKAGE).filter(|bytes| bytes.starts_with(PNG_SIGNATURE))
}

pub fn remove(dir: &Path, id: &str) -> io::Result<()> {
    if !is_valid_id(id) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not the id of a character"));
    }
    match fs::remove_dir_all(dir.join(id)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut out = io::Cursor::new(Vec::new());
        image::RgbaImage::new(width, height).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    fn palette(accent: &str) -> serde_json::Value {
        serde_json::json!({ "background": "#bfe3f7", "text": "#23405c", "soft": "#365a78",
            "surface": "#ffffff", "line": "#cbe3f1", "accent": accent })
    }

    /// A package of 32 pixels with a changing part of 16 x 8, and its line in the list.
    fn package(id: &str, version: u32, change: impl Fn(&mut serde_json::Value)) -> (Vec<u8>, Listed) {
        let mut json = serde_json::json!({
            "format": 1, "id": id, "version": version,
            "look": { "name": " Test ", "size": 32, "patch": [8, 8, 16, 8], "center": [0.5, 0.5], "sulks": true },
            "colors": { "day": palette("#2f6fae"), "night": palette("#f3d58f") },
            "picture": STANDARD.encode(png(64, 32 + 10 * 8)),
            "day": STANDARD.encode(png(16, 24)), "night": STANDARD.encode(png(16, 24)),
        });
        change(&mut json);
        let bytes = serde_json::to_vec(&json).unwrap();
        let sha256 = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        let listed = Listed {
            id: id.into(),
            name: "Test".into(),
            version,
            file: format!("{id}-v{version}.S.json"),
            size: bytes.len() as u64,
            sha256,
            preview: STANDARD.encode(png(4, 4)),
            place: 0,
        };
        (bytes, listed)
    }

    #[test]
    fn ids_are_safe_as_names_of_folders() {
        for good in ["reze", "sandrone-1", "a", "x9"] {
            assert!(is_valid_id(good), "{good}");
        }
        for bad in ["", "..", "a/b", "a\\b", "A", ".new-a", "-a", "é", "a b", "c:", &"a".repeat(41)] {
            assert!(!is_valid_id(bad), "{bad}");
            assert!(picture(Path::new("."), bad, Part::Day).is_none());
            assert!(remove(Path::new("."), bad).is_err());
        }
    }

    #[test]
    fn names_of_packages_stay_in_their_folder() {
        for good in ["reze-v1.json", "sandrone-1-v12.S.json"] {
            assert!(is_file_name(good), "{good}");
        }
        for bad in ["", "a.png", ".json", "../a.json", "a/b.json", "a..json", "a.json?x=.json", "a b.json", "%2e.json"] {
            assert!(!is_file_name(bad), "{bad}");
        }
    }

    #[test]
    fn a_package_is_saved_replaced_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        assert!(installed(dir.path()).is_empty());
        for version in [1, 2] {
            let (bytes, listed) = package("test-s", version, |_| {});
            let (character, pictures) = unpack(&bytes, &listed).unwrap();
            save(dir.path(), &character, &pictures).unwrap();
            let found = installed(dir.path());
            assert_eq!((found.len(), found[0].version, found[0].look.name.as_str()), (1, version, "Test"));
            assert!(found[0].look.sulks && found[0].look.backdrop == Backdrop::Picture);
        }
        assert_eq!(picture(dir.path(), "test-s", Part::Night), Some(png(16, 24)));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1, "nothing is left over");
        remove(dir.path(), "test-s").unwrap();
        remove(dir.path(), "test-s").unwrap();
        assert!(installed(dir.path()).is_empty());
    }

    #[test]
    fn they_are_in_the_order_of_the_list() {
        let dir = tempfile::tempdir().unwrap();
        // Downloaded in another order; what a package says about its place does not count.
        for (id, place) in [("mia", 7), ("ada", 9), ("zoe", 2)] {
            let (bytes, listed) = package(id, 1, |json| json["place"] = 0.into());
            let (character, pictures) = unpack(&bytes, &Listed { place, ..listed }).unwrap();
            save(dir.path(), &character, &pictures).unwrap();
        }
        let order: Vec<_> = installed(dir.path()).into_iter().map(|c| (c.id, c.place)).collect();
        assert_eq!(order, [("zoe".into(), 2), ("mia".into(), 7), ("ada".into(), 9)]);
    }

    #[test]
    fn a_package_that_does_not_fit_is_refused() {
        let (bytes, listed) = package("test-s", 1, |_| {});
        assert!(unpack(&bytes, &listed).is_some());
        let mut other = bytes.clone();
        *other.last_mut().unwrap() = b' ';
        assert!(unpack(&other, &listed).is_none(), "another SHA-256");
        assert!(unpack(&bytes, &Listed { version: 2, ..listed.clone() }).is_none(), "another version");

        type Change = fn(&mut serde_json::Value);
        let changes: [(&str, Change); 9] = [
            ("format", |j| j["format"] = 2.into()),
            ("another id", |j| j["id"] = "other".into()),
            ("no name", |j| j["look"]["name"] = " ".into()),
            ("patch outside", |j| j["look"]["patch"] = serde_json::json!([20, 8, 16, 8])),
            ("not a colour", |j| j["colors"]["day"]["accent"] = "url(//x)".into()),
            ("not a picture", |j| j["picture"] = STANDARD.encode("<svg onload=x>").into()),
            ("half a picture", |j| j["day"] = STANDARD.encode(&png(16, 24)[..40]).into()),
            ("too few states", |j| j["picture"] = STANDARD.encode(png(64, 60)).into()),
            ("huge background", |j| j["night"] = STANDARD.encode(png(1024, 1025)).into()),
        ];
        for (name, change) in changes {
            let (bytes, listed) = package("test-s", 1, change);
            assert!(unpack(&bytes, &listed).is_none(), "{name}");
        }
    }

    #[test]
    fn the_list_leaves_out_what_it_cannot_read() {
        let (_, one) = package("test-s", 1, |_| {});
        let line = |id: &str| {
            serde_json::json!({ "id": id, "name": one.name, "version": 1, "file": "a-v1.S.json", "size": 9, "sha256": one.sha256, "preview": one.preview })
        };
        let list = |lines: Vec<serde_json::Value>| serde_json::to_vec(&serde_json::json!({ "format": 1, "characters": lines })).unwrap();
        let found = read_list(&list(vec![line("a"), line("../b"), line("a"), serde_json::json!({ "id": 7 }), line("c")])).unwrap();
        assert_eq!(found.iter().map(|l| (l.id.as_str(), l.place)).collect::<Vec<_>>(), [("a", 0), ("c", 4)]);
        assert_eq!(read_list(&list(vec![])), Err(Problem::Nothing));
        assert_eq!(read_list(b"<html>"), Err(Problem::Failed));
        assert_eq!(read_list(br#"{"format":9,"characters":[]}"#), Err(Problem::Failed));
    }

    #[test]
    fn the_list_and_a_package_come_from_a_server() {
        let (bytes, one) = package("test-s", 3, |_| {});
        let list = serde_json::to_vec(&serde_json::json!({ "format": 1, "characters": [
            { "id": one.id, "name": one.name, "version": 3, "file": one.file, "size": one.size, "sha256": one.sha256, "preview": one.preview }
        ] }))
        .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let source = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            for _ in 0..3 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
                let first = lines.next().unwrap();
                lines.take_while(|line| !line.is_empty()).for_each(drop);
                let (status, body) = match first.split(' ').nth(1).unwrap() {
                    "/index.json" => ("200 OK", &list[..]),
                    "/test-s-v3.S.json" => ("200 OK", &bytes[..]),
                    _ => ("404 Not Found", &b""[..]),
                };
                write!(stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
                stream.write_all(body).unwrap();
            }
        });
        let dir = tempfile::tempdir().unwrap();
        let found = fetch_list(&source).unwrap();
        install(&source, &found[0], dir.path()).unwrap();
        assert_eq!(installed(dir.path())[0].version, 3);
        assert_eq!(install(&source, &Listed { file: "test-s-v4.S.json".into(), ..one }, dir.path()), Err(Problem::Failed));
        assert_eq!(installed(dir.path())[0].version, 3, "the one before stays");
        server.join().unwrap();
        assert_eq!(fetch_list(&source), Err(Problem::Offline));
    }

    /// What is in `characters/` of this repository is what everybody gets.
    #[test]
    fn our_own_packages_can_be_installed() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("characters");
        let list = read_list(&fs::read(folder.join("index.json")).unwrap()).unwrap();
        let lines: List = serde_json::from_slice(&fs::read(folder.join("index.json")).unwrap()).unwrap();
        assert_eq!(list.len(), lines.characters.len(), "every line can be read");
        for slot in 1..=crate::looks::SLOTS {
            let id = crate::looks::id_of(slot).unwrap();
            let line = list.iter().find(|one| one.id == id).unwrap();
            assert_eq!(line.place, crate::looks::place_of(slot), "{id}: new characters go to the end of the list");
        }
        for one in list {
            let bytes = fs::read(folder.join(&one.file)).unwrap();
            assert_eq!(bytes.len() as u64, one.size, "{}", one.id);
            let (character, _) = unpack(&bytes, &one).unwrap_or_else(|| panic!("{} can't be used", one.id));
            assert_eq!(character.look.name, one.name);
        }
    }
}
