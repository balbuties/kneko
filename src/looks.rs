//! A person's own pixel pictures for the New Tab page. Each one is two files in the profile,
//! `looks/<n>.png` and `looks/<n>.json`, and never leaves the computer.
//!
//! The picture is one sheet: the portrait by day and by night next to each other, and under them the
//! part of the face that changes (eyes, cheeks, mouth), once for each state. The page only copies
//! parts of it, so nothing in these files can run.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// How many pictures a profile can hold.
pub const SLOTS: u8 = 3;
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
}

impl Look {
    fn is_valid(&self) -> bool {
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

fn read_limited(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path).ok()?.take(limit + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

fn file(dir: &Path, slot: u8, extension: &str) -> PathBuf {
    dir.join(format!("{slot}.{extension}"))
}

/// The pictures of this profile with their slot. Reads only the small descriptions.
pub fn load(dir: &Path) -> Vec<(u8, Look)> {
    (1..=SLOTS)
        .filter_map(|slot| {
            let text = read_limited(&file(dir, slot, "json"), MAX_DESCRIPTION)?;
            let mut look = match serde_json::from_slice::<Look>(&text) {
                Ok(look) if look.is_valid() && file(dir, slot, "png").is_file() => look,
                Ok(_) => {
                    tracing::warn!("picture {slot} of the New Tab page can't be used");
                    return None;
                }
                Err(e) => {
                    tracing::warn!("could not read picture {slot} of the New Tab page: {e}");
                    return None;
                }
            };
            look.name = look.name.trim().chars().take(24).collect();
            Some((slot, look))
        })
        .collect()
}

/// The sheet of one picture, read from disk each time so that nothing stays in memory.
pub fn picture(dir: &Path, slot: u8) -> Option<Vec<u8>> {
    if !(1..=SLOTS).contains(&slot) {
        return None;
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
        assert!(load(&dir).is_empty());

        fs::write(file(&dir, 1, "json"), GOOD).unwrap();
        assert!(load(&dir).is_empty(), "no picture yet");
        fs::write(file(&dir, 1, "png"), PNG_SIGNATURE).unwrap();
        let found = load(&dir);
        assert_eq!(found.len(), 1);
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
            assert!(load(&dir).is_empty(), "{bad}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_png_files_of_known_slots_are_served() {
        let dir = std::env::temp_dir().join(format!("looks-serve-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(file(&dir, 1, "png"), PNG_SIGNATURE).unwrap();
        fs::write(file(&dir, 2, "png"), "<html>").unwrap();
        fs::write(file(&dir, SLOTS + 1, "png"), PNG_SIGNATURE).unwrap();
        assert!(picture(&dir, 1).is_some());
        assert!(picture(&dir, 2).is_none(), "not a picture");
        assert!(picture(&dir, SLOTS + 1).is_none() && picture(&dir, 0).is_none());
        let huge = [PNG_SIGNATURE, &vec![0; MAX_PICTURE as usize][..]].concat();
        fs::write(file(&dir, 1, "png"), huge).unwrap();
        assert!(picture(&dir, 1).is_none(), "too large");
        fs::remove_dir_all(&dir).unwrap();
    }
}
