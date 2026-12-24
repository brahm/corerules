//! Reads the files of an ISO 9660 CD image, such as the Core Rules CDs,
//! without mounting it.
//!
//! Names come from the Joliet tree when the image has one, else from the
//! plain ISO 9660 tree, shown as Linux shows a mounted CD: the `;1` version
//! and a trailing dot are dropped and plain names are lowercased
//! (`DATABASE/RACE.DAT;1` is `database/race.dat`).

use std::cell::RefCell;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// Sectors before the first volume descriptor.
const SYSTEM_AREA: u64 = 16;
const SECTOR: u64 = 2048;

/// A file or folder in the image.
#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub is_dir: bool,
    extent: u32,
    /// In bytes; of a folder, the size of its records.
    pub size: u32,
}

/// The most bytes the records of one folder take, some 10,000 names: the
/// list of a folder is kept while those inside it are read.
const MOST_FOLDER_BYTES: u32 = 1 << 20;

/// An ISO 9660 image, read by sector; Joliet names when it has them.
pub struct Image {
    file: RefCell<File>,
    block: u64,
    joliet: bool,
    root: Entry,
}

impl Image {
    /// Whether `path` starts like an ISO 9660 image.
    pub fn is_image(path: &Path) -> bool {
        let mut magic = [0u8; 6];
        File::open(path)
            .and_then(|mut f| {
                f.seek(SeekFrom::Start(SYSTEM_AREA * SECTOR))?;
                f.read_exact(&mut magic)
            })
            .is_ok()
            && &magic[1..] == b"CD001"
    }

    /// Opens the image, reading its volume descriptors.
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut primary = None;
        let mut joliet = None;
        for n in SYSTEM_AREA.. {
            let mut d = [0u8; SECTOR as usize];
            file.seek(SeekFrom::Start(n * SECTOR))?;
            file.read_exact(&mut d)?;
            if &d[1..6] != b"CD001" {
                return Err(invalid("not an ISO 9660 image"));
            }
            match d[0] {
                1 if primary.is_none() => primary = Some(d),
                // A supplementary descriptor with a UCS-2 escape sequence.
                2 if d[88..90] == *b"%/" && matches!(d[90], b'@' | b'C' | b'E') => {
                    joliet.get_or_insert(d);
                }
                255 => break,
                _ => {}
            }
        }
        let is_joliet = joliet.is_some();
        let d = joliet
            .or(primary)
            .ok_or_else(|| invalid("no volume descriptor"))?;
        let block = u64::from(u16::from_le_bytes([d[128], d[129]]));
        if block == 0 {
            return Err(invalid("block size 0"));
        }
        let root = record(&d[156..190], is_joliet)
            .ok_or_else(|| invalid("bad root directory"))?
            .1;
        Ok(Self {
            file: RefCell::new(file),
            block,
            joliet: is_joliet,
            root: Entry {
                name: String::new(),
                ..root
            },
        })
    }

    /// The root folder.
    pub fn root(&self) -> &Entry {
        &self.root
    }

    /// The contents of a file, or the raw records of a folder.
    pub fn read(&self, entry: &Entry) -> io::Result<Vec<u8>> {
        let mut file = self.file.borrow_mut();
        let start = u64::from(entry.extent) * self.block;
        // The record's size comes from the image; a size past the image's
        // end would be allocated before the read could fail.
        if start + u64::from(entry.size) > file.metadata()?.len() {
            return Err(invalid("file record past the end of the image"));
        }
        file.seek(SeekFrom::Start(start))?;
        let mut data = vec![0; entry.size as usize];
        file.read_exact(&mut data)?;
        Ok(data)
    }

    /// The entries of a folder, without `.` and `..`.
    pub fn list(&self, dir: &Entry) -> io::Result<Vec<Entry>> {
        if dir.size > MOST_FOLDER_BYTES {
            return Err(invalid("folder too large"));
        }
        let data = self.read(dir)?;
        let mut entries = Vec::new();
        let mut at = 0;
        while at < data.len() {
            let len = usize::from(data[at]);
            if len == 0 {
                // Records do not cross sectors; the rest of this one is padding.
                at = (at / SECTOR as usize + 1) * SECTOR as usize;
                continue;
            }
            let rec = data
                .get(at..at + len)
                .ok_or_else(|| invalid("directory record past its folder"))?;
            match record(rec, self.joliet) {
                Some((false, entry)) => entries.push(entry),
                Some((true, _)) => {}
                None => return Err(invalid("bad directory record")),
            }
            at += len;
        }
        Ok(entries)
    }
}

/// A directory record, with whether it is `.` or `..`.
fn record(rec: &[u8], joliet: bool) -> Option<(bool, Entry)> {
    let name_len = usize::from(*rec.get(32)?);
    let id = rec.get(33..33 + name_len)?;
    let extent = u32::from_le_bytes(rec.get(2..6)?.try_into().ok()?);
    let size = u32::from_le_bytes(rec.get(10..14)?.try_into().ok()?);
    let is_dir = rec[25] & 2 != 0;
    if id == [0] || id == [1] {
        let entry = Entry {
            name: String::new(),
            is_dir,
            extent,
            size,
        };
        return Some((true, entry));
    }
    let mut name = if joliet {
        let units: Vec<u16> = (0..id.len() / 2)
            .map(|i| u16::from_be_bytes([id[2 * i], id[2 * i + 1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        id.iter().map(|&b| char::from(b)).collect::<String>()
    };
    if !is_dir && let Some(semi) = name.rfind(';') {
        name.truncate(semi);
    }
    if !is_dir && name.ends_with('.') {
        name.pop();
    }
    if !joliet {
        name.make_ascii_lowercase();
    }
    // The name becomes one path component when the image is extracted;
    // a name that is a path, or that names a parent, is not one. A colon
    // would make a drive-relative path on Windows (`c:x`).
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\', ':', '\0']) {
        return None;
    }
    Some((
        false,
        Entry {
            name,
            is_dir,
            extent,
            size,
        },
    ))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A directory record for `name`.
    pub(crate) fn rec(name: &[u8], extent: u32, size: u32, dir: bool) -> Vec<u8> {
        let mut r = vec![0u8; 33];
        r[2..6].copy_from_slice(&extent.to_le_bytes());
        r[10..14].copy_from_slice(&size.to_le_bytes());
        r[25] = if dir { 2 } else { 0 };
        r[32] = name.len() as u8;
        r.extend_from_slice(name);
        if r.len() % 2 == 1 {
            r.push(0);
        }
        r[0] = r.len() as u8;
        r
    }

    /// An image: the primary descriptor in sector 16, the terminator in
    /// 17, and `sectors` from 18 on, the first of them the root folder.
    pub(crate) fn image(sectors: &[Vec<u8>]) -> Vec<u8> {
        const S: usize = SECTOR as usize;
        let mut img = vec![0u8; (18 + sectors.len()) * S];
        let pvd = &mut img[16 * S..17 * S];
        pvd[0] = 1;
        pvd[1..6].copy_from_slice(b"CD001");
        pvd[128..130].copy_from_slice(&2048u16.to_le_bytes());
        let root = rec(&[0], 18, 2048, true);
        pvd[156..156 + root.len()].copy_from_slice(&root);
        img[17 * S] = 255;
        img[17 * S + 1..17 * S + 6].copy_from_slice(b"CD001");
        for (at, sector) in (18 * S..).step_by(S).zip(sectors) {
            img[at..at + sector.len()].copy_from_slice(sector);
        }
        img
    }

    #[test]
    fn reads_a_small_image() {
        let mut dir = rec(&[0], 18, 2048, true);
        dir.extend(rec(&[1], 18, 2048, true));
        dir.extend(rec(b"RACE.DAT;1", 19, 5, false));
        dir.extend(rec(b"BOOKS", 18, 2048, true));
        let img = image(&[dir, b"hello".to_vec()]);

        let path = std::env::temp_dir().join(format!("cr-iso-test-{}.iso", std::process::id()));
        std::fs::write(&path, &img).unwrap();
        assert!(Image::is_image(&path));
        let image = Image::open(&path).unwrap();
        let entries = image.list(image.root()).unwrap();
        let names: Vec<_> = entries
            .iter()
            .map(|e| (e.name.as_str(), e.is_dir))
            .collect();
        assert_eq!(names, [("race.dat", false), ("books", true)]);
        assert_eq!(image.read(&entries[0]).unwrap(), b"hello");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn names_that_are_paths_and_sizes_past_the_image_are_refused() {
        for bad in [
            &b"../ESCAPE.TXT;1"[..],
            b"A/B",
            b"A\\B",
            b"C:X",
            b"..",
            b".",
        ] {
            assert!(record(&rec(bad, 19, 5, false), false).is_none(), "{bad:?}");
        }
        let mut joliet = Vec::new();
        for unit in "../x".encode_utf16() {
            joliet.extend_from_slice(&unit.to_be_bytes());
        }
        assert!(record(&rec(&joliet, 19, 5, false), true).is_none());

        let img = image(&[Vec::new(), Vec::new()]);
        let path = std::env::temp_dir().join(format!("cr-iso-size-{}.iso", std::process::id()));
        std::fs::write(&path, &img).unwrap();
        let image = Image::open(&path).unwrap();
        let (_, huge) = record(&rec(b"BIG.DAT;1", 19, u32::MAX, false), false).unwrap();
        assert!(image.read(&huge).is_err());
        // A folder is refused by its size, whatever the image holds.
        let folder = |size| record(&rec(b"A", 0, size, true), false).unwrap().1;
        let sparse = std::fs::File::options().write(true).open(&path).unwrap();
        sparse.set_len(2 * u64::from(MOST_FOLDER_BYTES)).unwrap();
        assert!(image.list(&folder(18 * SECTOR as u32)).is_err());
        let last = 17 * SECTOR as u32;
        assert!(image.read(&folder(MOST_FOLDER_BYTES + last)).is_ok());
        let refused = image.list(&folder(MOST_FOLDER_BYTES + 1)).unwrap_err();
        assert_eq!(refused.to_string(), "folder too large");
        std::fs::remove_file(path).unwrap();
    }
}
