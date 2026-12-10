//! Version artwork for the engine cards. It is read from the Epic Games Launcher installed on
//! this PC, which carries it inside its program, and kept in the local data folder. Epic's
//! pictures are never bundled with this application. Versions without one use our own
//! pictures, which are part of the program.
use crate::storage;
use image::{DynamicImage, GenericImageView, RgbaImage};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const FORMAT: u32 = 1;
const PREFIX: &[u8] = b"/assets/ue-";
const SUFFIX: &[u8] = b".webp";
const MAX_ASSET: u64 = 4 * 1024 * 1024;
const MAX_SECTION: u32 = 256 * 1024 * 1024;
/// Twice the size of a card thumbnail, so it stays sharp on scaled displays.
const SIZE: u32 = 232;

macro_rules! pictures {
    ($($version:literal)*) => {
        &[$(($version, include_bytes!(concat!("../assets/engine-art/", $version, ".jpg")))),*]
    };
}

/// Our own pictures. A new version needs one in `assets/engine-art` and its number here.
const PICTURES: &[(&str, &[u8])] = pictures![
    "4.1" "4.2" "4.3" "4.4" "4.5" "4.6" "4.7" "4.8" "4.9" "4.10" "4.11" "4.12" "4.13" "4.14"
    "4.15" "4.16" "4.17" "4.18" "4.19" "4.20" "4.21" "4.22" "4.23" "4.24" "4.25" "4.26" "4.27"
    "5.0" "5.1" "5.2" "5.3" "5.4" "5.5" "5.6" "5.7" "5.8" "5.9" "6.0"
];

/// Our own square picture for a version such as "5.8", if there is one.
pub fn picture(version: &str) -> Option<RgbaImage> {
    let (_, bytes) = PICTURES.iter().find(|(name, _)| *name == version)?;
    Some(image::load_from_memory(bytes).ok()?.to_rgba8())
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Index {
    format: u32,
    /// Modification time and size of the launcher the images came from.
    launcher: (u64, u64),
    names: Vec<String>,
}

/// Names of Epic's pictures for an engine version, best match first.
pub fn names(major: u64, minor: u64, preview: Option<&str>) -> Vec<String> {
    let version = format!("ue-{major}-{minor}");
    let preview =
        preview.map(|label| format!("{version}-{}", label.to_ascii_lowercase().replace(' ', "-")));
    preview.into_iter().chain([version]).collect()
}

/// Epic's pictures. The launcher is read again only after Epic has updated it.
pub fn load_launcher() -> Vec<(String, RgbaImage)> {
    let launcher = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join("Epic Games/Launcher/EpicGamesLauncher.exe");
    load_from(&launcher, &storage::data_dir().join("engine-art"))
}

fn load_from(launcher: &Path, cache: &Path) -> Vec<(String, RgbaImage)> {
    let index_path = cache.join("index.json");
    let mut index: Index = storage::read_json(&index_path).unwrap_or_default();
    if let Some(stamp) = stamp(launcher)
        && (index.format != FORMAT || index.launcher != stamp)
    {
        for (name, bytes) in extract(launcher).unwrap_or_default() {
            if storage::write_atomic(&cache.join(format!("{name}.webp")), &bytes).is_ok()
                && !index.names.contains(&name)
            {
                index.names.push(name);
            }
        }
        index.format = FORMAT;
        index.launcher = stamp;
        let _ = storage::write_json(&index_path, &index);
    }
    index
        .names
        .iter()
        .filter(|name| valid_name(name))
        .filter_map(|name| {
            let bytes = std::fs::read(cache.join(format!("{name}.webp"))).ok()?;
            let image = thumbnail(&bytes)?;
            let image = image.resize_exact(SIZE, SIZE, image::imageops::FilterType::Lanczos3);
            Some((name.clone(), image.to_rgba8()))
        })
        .collect()
}

fn stamp(path: &Path) -> Option<(u64, u64)> {
    let data = std::fs::metadata(path).ok()?;
    let modified = data.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((modified.as_secs(), data.len()))
}

fn valid_name(name: &str) -> bool {
    name.strip_prefix("ue-")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Epic also ships wide pictures under the same names. Cards use the square ones.
fn thumbnail(bytes: &[u8]) -> Option<DynamicImage> {
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).ok()?;
    let (width, height) = image.dimensions();
    (width == height && width > 0).then_some(image)
}

struct Section {
    /// Address of the first byte once the program is loaded.
    address: u64,
    bytes: Vec<u8>,
}
impl Section {
    fn u64(&self, offset: usize) -> Option<u64> {
        let bytes = self.bytes.get(offset..offset.checked_add(8)?)?;
        Some(u64::from_le_bytes(bytes.try_into().ok()?))
    }
    fn slice(&self, address: u64, length: u64) -> Option<&[u8]> {
        let start = usize::try_from(address.checked_sub(self.address)?).ok()?;
        let end = start.checked_add(usize::try_from(length).ok()?)?;
        self.bytes.get(start..end)
    }
}

/// Read the constant data section of a 64-bit Windows program.
fn read_constants(path: &Path) -> Option<Section> {
    let mut file = File::open(path).ok()?;
    let mut header = vec![];
    file.by_ref().take(8192).read_to_end(&mut header).ok()?;
    let u16_at = |at: usize| Some(u16::from_le_bytes(header.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(header.get(at..at + 4)?.try_into().ok()?));
    let pe = u32_at(0x3c)? as usize;
    if header.get(pe..pe.checked_add(4)?)? != b"PE\0\0" || u16_at(pe + 24)? != 0x20b {
        return None;
    }
    let base = u64::from_le_bytes(header.get(pe + 48..pe + 56)?.try_into().ok()?);
    let table = pe + 24 + usize::from(u16_at(pe + 20)?);
    let entry = (0..usize::from(u16_at(pe + 6)?))
        .map(|index| table + index * 40)
        .find(|&at| header.get(at..at + 8) == Some(b".rdata\0\0"))?;
    let length = u32_at(entry + 16)?;
    if length > MAX_SECTION {
        return None;
    }
    let mut bytes = vec![0; length as usize];
    file.seek(SeekFrom::Start(u32_at(entry + 20)?.into()))
        .ok()?;
    file.read_exact(&mut bytes).ok()?;
    Some(Section {
        address: base.checked_add(u32_at(entry + 12)?.into())?,
        bytes,
    })
}

/// The launcher keeps a table of file name and contents pairs, each an address and a length.
fn extract(launcher: &Path) -> Option<Vec<(String, Vec<u8>)>> {
    let section = read_constants(launcher)?;
    let mut keys = HashMap::new();
    for at in positions(&section.bytes, PREFIX) {
        let rest = &section.bytes[at + PREFIX.len()..];
        let length = rest
            .iter()
            .take(64)
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            .count();
        // Names end with a dash and an eight character build hash.
        if length < 10 || !rest[length..].starts_with(SUFFIX) || rest[length - 9] != b'-' {
            continue;
        }
        let name = format!("ue-{}", String::from_utf8_lossy(&rest[..length - 9]));
        if valid_name(&name) {
            let total = (PREFIX.len() + length + SUFFIX.len()) as u64;
            keys.insert(section.address + at as u64, (total, name));
        }
    }
    let mut found = vec![];
    for at in (0..section.bytes.len()).step_by(8) {
        let Some((length, name)) = section.u64(at).and_then(|address| keys.get(&address)) else {
            continue;
        };
        let contents = || {
            if section.u64(at + 8)? != *length {
                return None;
            }
            let size = section.u64(at + 24).filter(|size| *size <= MAX_ASSET)?;
            let bytes = unpack(section.slice(section.u64(at + 16)?, size)?)?;
            thumbnail(&bytes).map(|_| bytes)
        };
        if let Some(bytes) = contents() {
            found.push((name.clone(), bytes));
        }
    }
    Some(found)
}

fn positions<'a>(bytes: &'a [u8], needle: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    bytes
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte == needle[0])
        .map(|(at, _)| at)
        .filter(|at| bytes[*at..].starts_with(needle))
}

fn unpack(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.starts_with(b"RIFF") {
        return Some(bytes.to_vec());
    }
    let mut output = vec![];
    brotli_decompressor::Decompressor::new(bytes, 4096)
        .take(MAX_ASSET)
        .read_to_end(&mut output)
        .ok()?;
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn webp(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(vec![]);
        RgbaImage::from_pixel(width, height, image::Rgba([10, 20, 30, 255]))
            .write_to(&mut bytes, image::ImageFormat::WebP)
            .unwrap();
        bytes.into_inner()
    }

    /// A minimal program with one data section holding the given files.
    fn program(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        const BASE: u64 = 0x1_4000_0000;
        const RVA: u32 = 0x1000;
        let mut data = vec![0; files.len() * 32];
        for (index, (name, contents)) in files.iter().enumerate() {
            let mut pair = vec![];
            for bytes in [name.as_bytes(), contents] {
                pair.extend((BASE + u64::from(RVA) + data.len() as u64).to_le_bytes());
                pair.extend((bytes.len() as u64).to_le_bytes());
                data.extend(bytes);
            }
            data[index * 32..index * 32 + 32].copy_from_slice(&pair);
        }
        let mut program = vec![0; 0x200];
        program[0x3c] = 0x40;
        program[0x40..0x44].copy_from_slice(b"PE\0\0");
        program[0x46] = 1;
        program[0x54] = 0xf0;
        program[0x58..0x5a].copy_from_slice(&0x20b_u16.to_le_bytes());
        program[0x70..0x78].copy_from_slice(&BASE.to_le_bytes());
        let section = 0x40 + 24 + 0xf0;
        program[section..section + 6].copy_from_slice(b".rdata");
        for (at, value) in [(12, RVA), (16, data.len() as u32), (20, 0x200)] {
            program[section + at..section + at + 4].copy_from_slice(&value.to_le_bytes());
        }
        program.extend(data);
        program
    }

    #[test]
    fn square_version_images_are_copied_once_and_survive_a_removed_launcher() {
        let temp = tempfile::tempdir().unwrap();
        let launcher = temp.path().join("launcher.exe");
        let cache = temp.path().join("cache");
        std::fs::write(
            &launcher,
            program(&[
                ("/assets/ue-5-8-f0ccMJyC.webp", webp(8, 8)),
                ("/assets/ue-5-8-BRZFC1H4.webp", webp(16, 9)),
                ("/assets/ue-5-9-preview-2-BJDXdvzC.webp", webp(8, 8)),
                ("/assets/ue-hover-01-BWDZFOhC.webp", webp(8, 8)),
            ]),
        )
        .unwrap();
        for _ in 0..2 {
            let mut names: Vec<_> = load_from(&launcher, &cache)
                .into_iter()
                .map(|(name, image)| {
                    assert_eq!(image.dimensions(), (SIZE, SIZE));
                    name
                })
                .collect();
            names.sort();
            assert_eq!(names, ["ue-5-8", "ue-5-9-preview-2"]);
            let _ = std::fs::remove_file(&launcher);
        }
    }

    #[test]
    fn missing_or_unreadable_launchers_have_no_images() {
        let temp = tempfile::tempdir().unwrap();
        let launcher = temp.path().join("launcher.exe");
        assert!(load_from(&launcher, &temp.path().join("cache")).is_empty());
        let valid = program(&[("/assets/ue-5-8-f0ccMJyC.webp", webp(8, 8))]);
        for length in [0, 10, 0x50, 0x1ff, 0x210, valid.len() - 1] {
            std::fs::write(&launcher, &valid[..length]).unwrap();
            assert!(extract(&launcher).unwrap_or_default().is_empty());
        }
    }

    #[test]
    fn every_bundled_picture_is_a_square() {
        for (version, _) in PICTURES {
            assert_eq!(picture(version).unwrap().dimensions(), (188, 188));
        }
        assert!(picture("4.0").is_none());
        assert!(picture("5.8.1").is_none());
    }

    #[test]
    fn previews_fall_back_to_the_version_image() {
        assert_eq!(
            names(5, 9, Some("Preview 2")),
            ["ue-5-9-preview-2", "ue-5-9"]
        );
        assert_eq!(names(5, 8, None), ["ue-5-8"]);
        assert!(!valid_name("ue-../x"));
    }

    #[test]
    #[ignore = "Read-only check against the locally installed Epic Games Launcher"]
    fn local_launcher_images() {
        let temp = tempfile::tempdir().unwrap();
        let launcher = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
            .join("Epic Games/Launcher/EpicGamesLauncher.exe");
        for _ in 0..2 {
            let start = std::time::Instant::now();
            let names: Vec<_> = load_from(&launcher, temp.path())
                .into_iter()
                .map(|(name, _)| name)
                .collect();
            println!("{:?} {names:?}", start.elapsed());
            assert!(names.contains(&"ue-5-8".to_owned()));
        }
    }
}
