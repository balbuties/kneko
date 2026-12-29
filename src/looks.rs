//! The pixel pictures for the New Tab page: four that come with the program (`assets/looks`), and a
//! person's own in their places. An own one is two files in the profile, `looks/<n>.png` and
//! `looks/<n>.json`, and never leaves the computer.
//!
//! The picture is one sheet: the portrait by day and by night next to each other, and under them the
//! part of the face that changes (eyes, cheeks, mouth), once for each state. The page only copies
//! parts of it, so nothing in these files can run.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// How many pictures there are at most.
pub const SLOTS: u8 = 4;
/// States of the changing part, for day and for night each.
pub const STATES: u32 = 19;
/// Their names in the list of characters to download, by slot, and the version that is built in.
const BUILT_IN_IDS: [&str; SLOTS as usize] = ["reze", "reze-2", "sandrone-1", "sandrone-2"];
pub const BUILT_IN_VERSION: u32 = 1;
/// Their places in that list, which has the order in which all characters joined the project.
const BUILT_IN_PLACES: [u32; SLOTS as usize] = [0, 1, 3, 4];
/// Those that come with the program: description and sheet.
const BUILT_IN: [(&[u8], &[u8]); SLOTS as usize] = [
    (include_bytes!("../assets/looks/1.json"), include_bytes!("../assets/looks/1.png")),
    (include_bytes!("../assets/looks/2.json"), include_bytes!("../assets/looks/2.png")),
    (include_bytes!("../assets/looks/3.json"), include_bytes!("../assets/looks/3.png")),
    (include_bytes!("../assets/looks/4.json"), include_bytes!("../assets/looks/4.png")),
];
/// A sheet of the largest size is far below this.
const MAX_PICTURE: u64 = 1024 * 1024;
const MAX_DESCRIPTION: u64 = 4 * 1024;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Backdrop {
    /// Flat by day, stars by night.
    #[default]
    Plain,
    /// A field of grass and flowers.
    Meadow,
    /// Cream roses on light blue.
    Roses,
    /// The background of a downloaded character (`characters.rs`).
    Picture,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    #[serde(default)]
    pub name: String,
    /// Width and height of the portrait, in its own pixels.
    pub size: u16,
    /// The part that changes: left, top, width, height.
    pub patch: [u16; 4],
    /// Where the eyes are, as a part of the portrait (0 to 1).
    pub center: [f32; 2],
    #[serde(default)]
    pub backdrop: Backdrop,
    /// She minds being left: a bookmark opens a moment later, so that her face is seen.
    #[serde(default)]
    pub sulks: bool,
}

impl Look {
    pub(crate) fn is_valid(&self) -> bool {
        let [x, y, w, h] = self.patch.map(u32::from);
        let size = u32::from(self.size);
        (16..=256).contains(&size)
            && w > 0
            && h > 0
            && x + w <= size
            && y + h <= size
            && self.center.iter().all(|c| (0.0..=1.0).contains(c))
    }
}

/// The slot of the built-in character with this name in the list.
pub fn slot_of(id: &str) -> Option<u8> {
    BUILT_IN_IDS.iter().position(|built_in| *built_in == id).map(|at| at as u8 + 1)
}

/// The name in the list of the character in this slot.
pub fn id_of(slot: u8) -> Option<&'static str> {
    BUILT_IN_IDS.get(usize::from(slot.checked_sub(1)?)).copied()
}

/// The place in the list of the character in this slot.
pub fn place_of(slot: u8) -> u32 {
    slot.checked_sub(1).and_then(|at| BUILT_IN_PLACES.get(usize::from(at)).copied()).unwrap_or(u32::MAX)
}

fn read_limited(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path).ok()?.take(limit + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

fn file(dir: &Path, slot: u8, extension: &str) -> PathBuf {
    dir.join(format!("{slot}.{extension}"))
}

/// The description of the person's own picture in this place, if there is one that can be used.
fn own(dir: &Path, slot: u8) -> Option<Look> {
    let text = read_limited(&file(dir, slot, "json"), MAX_DESCRIPTION)?;
    match serde_json::from_slice::<Look>(&text) {
        Ok(look) if look.is_valid() && file(dir, slot, "png").is_file() => Some(look),
        Ok(_) => {
            tracing::warn!("picture {slot} of the New Tab page can't be used");
            None
        }
        Err(e) => {
            tracing::warn!("could not read picture {slot} of the New Tab page: {e}");
            None
        }
    }
}

/// The pictures with their slot, the person's own before those of the program. Reads only the small
/// descriptions.
pub fn load(dir: &Path) -> Vec<(u8, Look)> {
    (1..=SLOTS)
        .zip(BUILT_IN)
        .filter_map(|(slot, (built_in, _))| {
            let mut look = own(dir, slot).or_else(|| serde_json::from_slice(built_in).ok())?;
            look.name = look.name.trim().chars().take(24).collect();
            Some((slot, look))
        })
        .collect()
}

/// The sheet of one picture. An own one is read from disk each time so that nothing stays in memory.
pub fn picture(dir: &Path, slot: u8) -> Option<Vec<u8>> {
    let (_, built_in) = BUILT_IN.get(usize::from(slot.checked_sub(1)?))?;
    if own(dir, slot).is_none() {
        return Some(built_in.to_vec());
    }
    read_limited(&file(dir, slot, "png"), MAX_PICTURE).filter(|bytes| bytes.starts_with(PNG_SIGNATURE))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{"name":" Mine ","size":88,"patch":[34,27,50,31],"center":[0.5,0.5],"backdrop":"meadow"}"#;

    #[test]
    fn a_picture_needs_both_files_and_a_description_that_fits() {
        let dir = std::env::temp_dir().join(format!("looks-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert!((1..=SLOTS).all(|slot| own(&dir, slot).is_none()));

        fs::write(file(&dir, 1, "json"), GOOD).unwrap();
        assert!(own(&dir, 1).is_none(), "no picture yet");
        fs::write(file(&dir, 1, "png"), PNG_SIGNATURE).unwrap();
        let found = load(&dir);
        assert_eq!(found.len(), usize::from(SLOTS), "the other places keep the pictures of the program");
        assert_eq!((found[0].0, found[0].1.name.as_str()), (1, "Mine"));
        assert_eq!(found[0].1.backdrop, Backdrop::Meadow);

        for bad in [
            "not json",
            r#"{"size":8,"patch":[0,0,1,1],"center":[0,0]}"#,
            r#"{"size":4000,"patch":[0,0,1,1],"center":[0,0]}"#,
            r#"{"size":88,"patch":[60,0,50,1],"center":[0,0]}"#,
            r#"{"size":88,"patch":[0,0,0,1],"center":[0,0]}"#,
            r#"{"size":88,"patch":[0,0,1,1],"center":[0,7]}"#,
        ] {
            fs::write(file(&dir, 1, "json"), bad).unwrap();
            assert!(own(&dir, 1).is_none(), "{bad}");
            assert_eq!(load(&dir)[0].1.name, "Reze", "{bad}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_pictures_of_the_program_can_be_used() {
        let nowhere = Path::new("no such folder");
        let found = load(nowhere);
        let names: Vec<_> = found.iter().map(|(slot, look)| (*slot, look.name.as_str())).collect();
        assert_eq!(names, [(1, "Reze"), (2, "Reze 2"), (3, "Sandrone 1"), (4, "Sandrone 2")]);
        for (slot, look) in found {
            assert_eq!(id_of(slot).and_then(slot_of), Some(slot));
            assert!(look.is_valid(), "{slot}");
            let sheet = picture(nowhere, slot).unwrap();
            assert!(sheet.starts_with(PNG_SIGNATURE) && sheet.len() as u64 <= MAX_PICTURE, "{slot}");
            // The portrait by day and by night, then 19 states of the changing part for each.
            let side = |at: usize| u32::from_be_bytes(sheet[at..at + 4].try_into().unwrap());
            let (size, [_, _, w, h]) = (u32::from(look.size), look.patch.map(u32::from));
            assert_eq!(side(16), size * 2, "{slot}");
            assert!(side(20) >= size + 38_u32.div_ceil(size * 2 / w) * h, "{slot}");
        }
    }

    #[test]
    fn only_png_files_of_known_slots_are_served() {
        let dir = std::env::temp_dir().join(format!("looks-serve-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for slot in 1..=SLOTS + 1 {
            fs::write(file(&dir, slot, "json"), GOOD).unwrap();
            fs::write(file(&dir, slot, "png"), PNG_SIGNATURE).unwrap();
        }
        fs::write(file(&dir, 2, "png"), "<html>").unwrap();
        assert_eq!(picture(&dir, 1).as_deref(), Some(PNG_SIGNATURE), "the own one, not that of the program");
        assert!(picture(&dir, 2).is_none(), "not a picture");
        assert!(picture(&dir, SLOTS + 1).is_none() && picture(&dir, 0).is_none());
        let huge = [PNG_SIGNATURE, &vec![0; MAX_PICTURE as usize][..]].concat();
        fs::write(file(&dir, 1, "png"), huge).unwrap();
        assert!(picture(&dir, 1).is_none(), "too large");
        fs::remove_dir_all(&dir).unwrap();
    }
}
