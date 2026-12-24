//! Extract Data from CD…: copies what the app uses out of a Core Rules 2.0
//! or Expansion CD (its ISO image or the mounted CD) or out of an
//! installation into a data package, so the app runs without the CD or
//! Wine.
//!
//! The package holds the rules databases, user databases and characters,
//! the books, the Table Rolls tables, the two program files whose texts the
//! app reads (Table Rolls, NPC names) and the contents files of the help
//! books. It holds TSR/Wizards of the Coast content: it is for the user's
//! own use.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use cr_i18n::tr;

use crate::iso9660::{self, Image};
use crate::{DEFAULT_WINE_PATH, Error, Result, data_package_dir};

/// Which program the data comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edition {
    /// Core Rules 2.0 (`Program/Evermore.exe`).
    Core20,
    /// The Expansion (`Program/Tsrp3.exe`).
    Expansion,
}

impl Edition {
    /// The edition's identifier, as the data package names it.
    pub fn id(self) -> &'static str {
        match self {
            Edition::Core20 => "core20",
            Edition::Expansion => "expansion",
        }
    }
}

/// A file or folder of the source.
#[derive(Debug, Clone)]
enum Node {
    Path(PathBuf),
    Iso(iso9660::Entry),
}

/// What one extraction may still copy. The records of an image may share
/// folders and files, and the links of a folder may lead back into it or
/// to a device, so a small source can ask for more than any disk holds.
struct Quota {
    /// Files and folders.
    entries: u32,
    bytes: u64,
}

impl Quota {
    /// Far more than a CD of Core Rules holds, with the add-ons a user
    /// put in the installation.
    fn new() -> Self {
        Self {
            entries: 50_000,
            bytes: 2 << 30,
        }
    }

    /// Takes `bytes` of a file away; an error when there are not as many.
    fn take(&mut self, bytes: u64) -> io::Result<()> {
        self.bytes = self.bytes.checked_sub(bytes).ok_or_else(Self::spent)?;
        Ok(())
    }

    fn spent() -> io::Error {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "more files than a Core Rules CD holds",
        )
    }
}

/// How deep the folders copied may be; a CD's stop at 8.
const FOLDER_DEPTH: usize = 32;

/// Where the data is read from: a folder (a mounted CD, an installation
/// or a Wine prefix holding one) or an ISO image.
enum Tree {
    Folder,
    Iso(Image),
}

impl Tree {
    fn is_dir(&self, node: &Node) -> bool {
        match node {
            Node::Path(p) => p.is_dir(),
            Node::Iso(e) => e.is_dir,
        }
    }

    fn name(node: &Node) -> String {
        match node {
            Node::Path(p) => p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            Node::Iso(e) => e.name.clone(),
        }
    }

    fn list(&self, dir: &Node) -> io::Result<Vec<Node>> {
        match (self, dir) {
            (Tree::Iso(image), Node::Iso(e)) => {
                Ok(image.list(e)?.into_iter().map(Node::Iso).collect())
            }
            (_, Node::Path(p)) => {
                let mut nodes: Vec<Node> = fs::read_dir(p)?
                    .map(|e| e.map(|e| Node::Path(e.path())))
                    .collect::<io::Result<_>>()?;
                nodes.sort_by_key(Tree::name);
                Ok(nodes)
            }
            _ => unreachable!("a folder node in an image"),
        }
    }

    /// The entry named `name` in `dir`, without regard to case.
    fn entry(&self, dir: &Node, name: &str) -> Option<Node> {
        if let Node::Path(p) = dir {
            return crate::find_entry(p, name).map(Node::Path);
        }
        self.list(dir)
            .ok()?
            .into_iter()
            .find(|n| Tree::name(n).eq_ignore_ascii_case(name))
    }

    /// Follows `relative` from `dir`, matching each part without regard to case.
    fn find(&self, dir: &Node, relative: &str) -> Option<Node> {
        relative
            .split('/')
            .try_fold(dir.clone(), |d, name| self.entry(&d, name))
    }

    fn copy_file(&self, node: &Node, to: &Path, quota: &mut Quota) -> io::Result<()> {
        // Written fresh rather than with fs::copy, whose copy of the
        // permissions would leave files from a CD read-only.
        let mut out = File::create(to)?;
        match (self, node) {
            (Tree::Iso(image), Node::Iso(e)) => {
                let data = image.read(e)?;
                quota.take(data.len() as u64)?;
                out.write_all(&data)
            }
            // A pipe or a device is not a file of the installation.
            (_, Node::Path(p)) if !p.is_file() => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            )),
            // One byte past the quota tells that the file goes on.
            (_, Node::Path(p)) => {
                let mut file = File::open(p)?.take(quota.bytes + 1);
                quota.take(io::copy(&mut file, &mut out)?)
            }
            _ => unreachable!("a folder node in an image"),
        }
    }

    /// Copies a folder and everything in it, leaving out the `.bak`
    /// backups an earlier edit left. `depth` is how many folders above it
    /// were copied.
    fn copy_tree(&self, node: &Node, to: &Path, depth: usize, quota: &mut Quota) -> Result<()> {
        if quota.entries == 0 || depth > FOLDER_DEPTH {
            return Err(io_error(to, Quota::spent()));
        }
        quota.entries -= 1;
        if !self.is_dir(node) {
            return self
                .copy_file(node, to, quota)
                .map_err(|source| io_error(to, source));
        }
        // Reading the records of a folder costs as much as a file does.
        if let Node::Iso(e) = node {
            quota
                .take(u64::from(e.size))
                .map_err(|source| io_error(to, source))?;
        }
        fs::create_dir_all(to).map_err(|source| io_error(to, source))?;
        for child in self.list(node).map_err(|source| io_error(to, source))? {
            let name = Tree::name(&child);
            if !self.is_dir(&child) && name.ends_with(".bak") {
                continue;
            }
            self.copy_tree(&child, &to.join(name), depth + 1, quota)?;
        }
        Ok(())
    }
}

fn io_error(path: &Path, source: io::Error) -> Error {
    Error::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn app_data_dir() -> Result<PathBuf> {
    data_package_dir().ok_or_else(|| Error::Invalid(tr("The home folder is not known").to_owned()))
}

/// The writable copy of a read-only installation that the app opens in
/// its place, from [`local_copy`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalCopy {
    pub path: PathBuf,
    /// Whether it was made just now; else it was already there.
    pub made: bool,
    /// Where the Core Rules 2.0 package that was in the data folder went.
    pub moved: Option<PathBuf>,
}

/// Where the app saves the work done on `source`, an installation it
/// cannot write to (a mounted CD or ISO image): the package of the same
/// edition already in the app's data folder, which holds what was saved
/// the last time, else a new one copied from `source` as Extract Data from
/// CD… copies it. The original saves into the installation on the hard
/// disk, never onto the CD.
pub fn local_copy(source: &Path) -> Result<LocalCopy> {
    local_copy_in(source, &app_data_dir()?)
}

/// [`local_copy`] with `data` as the app's data folder.
pub fn local_copy_in(source: &Path, data: &Path) -> Result<LocalCopy> {
    let extraction = Extraction::probe(source)?;
    let (path, made, moved) = match extraction.existing_copy(data) {
        Some(path) => (path, false, None),
        None => {
            let dest = extraction.install_in(data)?;
            (dest.path, true, dest.moved)
        }
    };
    let writable = crate::Installation::open(&path).is_ok_and(|i| i.is_writable());
    if !writable {
        return Err(Error::Invalid(tr!(
            "Cannot save into {path}",
            path = path.display()
        )));
    }
    Ok(LocalCopy { path, made, moved })
}

/// A source found to hold Core Rules data, ready to be copied.
pub struct Extraction {
    source: PathBuf,
    tree: Tree,
    /// The folder holding `Database`.
    root: Node,
    edition: Edition,
}

/// Where [`Extraction::install`] put the package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    pub path: PathBuf,
    /// Whether it is the app's data folder, which the app opens on start.
    pub is_data_folder: bool,
    /// Where the Core Rules 2.0 package that was in the data folder went.
    pub moved: Option<PathBuf>,
}

impl Extraction {
    /// Looks at `source`: an ISO image of a Core Rules CD, the folder of a
    /// mounted CD, an installation (the folder holding `Database`) or a
    /// Wine prefix with Core Rules installed in the default place.
    pub fn probe(source: &Path) -> Result<Self> {
        let (tree, top) = if source.is_file() {
            if !Image::is_image(source) {
                return Err(Error::Invalid(tr!(
                    "{path} is neither a folder nor a CD image (.iso)",
                    path = source.display()
                )));
            }
            let image = Image::open(source).map_err(|e| io_error(source, e))?;
            let root = Node::Iso(image.root().clone());
            (Tree::Iso(image), root)
        } else {
            (Tree::Folder, Node::Path(source.to_path_buf()))
        };
        let root = [None, Some(DEFAULT_WINE_PATH)]
            .into_iter()
            .filter_map(|sub| match sub {
                None => Some(top.clone()),
                Some(sub) => tree.find(&top, sub),
            })
            .find(|root| tree.entry(root, "Database").is_some())
            .ok_or_else(|| Error::NotAnInstallation(source.to_path_buf()))?;
        let edition = match tree.find(&root, "Program/Tsrp3.exe") {
            Some(_) => Edition::Expansion,
            None => Edition::Core20,
        };
        Ok(Self {
            source: source.to_path_buf(),
            tree,
            root,
            edition,
        })
    }

    /// Which program the source holds.
    pub fn edition(&self) -> Edition {
        self.edition
    }

    /// `corerules-data-core20` or `corerules-data-expansion`.
    pub fn package_name(&self) -> String {
        format!("corerules-data-{}", self.edition.id())
    }

    /// Writes the package where the app finds it: into the app's data
    /// folder while it is free, else into a folder named after the package
    /// next to it (`~/.local/share/corerules/corerules-data-core20`).
    ///
    /// The Expansion is where the app makes and changes things, so it takes
    /// the data folder over from a Core Rules 2.0 package, which moves next
    /// to it under its package name.
    pub fn install(&self) -> Result<Destination> {
        self.install_in(&app_data_dir()?)
    }

    /// [`Extraction::install`] with `data` as the app's data folder.
    fn install_in(&self, data: &Path) -> Result<Destination> {
        let data = data.to_path_buf();
        let beside = |name: &str| data.with_file_name(name);
        if !data.exists() {
            self.write(&data)?;
            return Ok(Destination {
                path: data,
                is_data_folder: true,
                moved: None,
            });
        }
        let path = beside(&self.package_name());
        self.write(&path)?;
        let aside = beside(&format!("corerules-data-{}", Edition::Core20.id()));
        let replaces_core20 = self.edition == Edition::Expansion
            && crate::Installation::open(&data).is_ok_and(|i| i.is_core20())
            && !aside.exists();
        if replaces_core20 {
            fs::rename(&data, &aside).map_err(|e| io_error(&data, e))?;
            fs::rename(&path, &data).map_err(|e| io_error(&data, e))?;
            return Ok(Destination {
                path: data,
                is_data_folder: true,
                moved: Some(aside),
            });
        }
        Ok(Destination {
            path,
            is_data_folder: false,
            moved: None,
        })
    }

    /// A package of this edition already in the app's data folder `data`
    /// or next to it under its package name.
    fn existing_copy(&self, data: &Path) -> Option<PathBuf> {
        [data.to_path_buf(), data.with_file_name(self.package_name())]
            .into_iter()
            .find(|path| Extraction::probe(path).is_ok_and(|e| e.edition == self.edition))
    }

    /// The source as the package's README names it.
    fn root_display(&self) -> String {
        match &self.root {
            Node::Path(p) => p.display().to_string(),
            Node::Iso(_) => self.source.display().to_string(),
        }
    }

    /// Writes the package into the folder `dest`, which must not exist.
    /// It is put together next to `dest` and renamed into place, so an
    /// interrupted copy leaves nothing half-written at `dest`.
    pub fn write(&self, dest: &Path) -> Result<()> {
        if dest.exists() {
            return Err(Error::Invalid(tr!(
                "{path} already exists; move it away first",
                path = dest.display()
            )));
        }
        let name = dest
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let stage = dest.with_file_name(format!(".{name}.partial"));
        if stage.exists() {
            fs::remove_dir_all(&stage).map_err(|e| io_error(&stage, e))?;
        }
        let written = self
            .write_into(&stage)
            .and_then(|()| fs::rename(&stage, dest).map_err(|e| io_error(dest, e)));
        if written.is_err() {
            let _ = fs::remove_dir_all(&stage);
        }
        written
    }

    fn write_into(&self, dest: &Path) -> Result<()> {
        let tree = &self.tree;
        let quota = &mut Quota::new();
        let mkdir = |dir: &Path| fs::create_dir_all(dir).map_err(|e| io_error(dir, e));
        mkdir(dest)?;
        // Rules databases, user databases and characters.
        for dir in ["Database", "UserDbas", "Chars"] {
            match tree.entry(&self.root, dir) {
                Some(found) => tree.copy_tree(&found, &dest.join(dir), 0, quota)?,
                None => mkdir(&dest.join(dir))?,
            }
        }
        // The book reader, Table Rolls, and the portraits, item icons and
        // monster pictures.
        for dir in ["Books", "Tables", "Bitmaps"] {
            if let Some(found) = tree.entry(&self.root, dir) {
                tree.copy_tree(&found, &dest.join(dir), 0, quota)?;
            }
        }
        // Texts the original keeps inside its program (Table Rolls, NPC names).
        if let Some(program) = tree.entry(&self.root, "Program") {
            let to = dest.join("Program");
            mkdir(&to)?;
            for exe in ["Tsrp3.exe", "Evermore.exe"] {
                if let Some(found) = tree.entry(&program, exe) {
                    let path = to.join(Tree::name(&found));
                    tree.copy_tree(&found, &path, 0, quota)?;
                }
            }
        }
        // The help window: the help files and their contents files.
        if let Some(help) = tree.entry(&self.root, "Help") {
            let to = dest.join("Help");
            mkdir(&to)?;
            for file in tree.list(&help).map_err(|e| io_error(&to, e))? {
                let name = Tree::name(&file);
                let is_help = name.rsplit_once('.').is_some_and(|(_, ext)| {
                    ext.eq_ignore_ascii_case("hlp") || ext.eq_ignore_ascii_case("cnt")
                });
                if is_help && !tree.is_dir(&file) {
                    let path = to.join(name);
                    tree.copy_tree(&file, &path, 0, quota)?;
                }
            }
        }
        let date = crate::sheet::Timestamp::now_utc();
        let readme = format!(
            "Core Rules data package ({edition}), made by Core Rules from\n\
             {root}\n\
             on {year:04}-{month:02}-{day:02}.\n\
             \n\
             It holds TSR/Wizards of the Coast content from your own copy of AD&D Core\n\
             Rules 2.0. Keep it for your own use; do not redistribute it.\n\
             \n\
             The app finds it in {shown} (or open this folder with\n\
             \"Open Folder…\"). Characters and user databases you edit are saved here.\n",
            shown = crate::DATA_PACKAGE_SHOWN,
            edition = self.edition.id(),
            root = self.root_display(),
            year = date.year,
            month = date.month,
            day = date.day,
        );
        let path = dest.join("README.txt");
        fs::write(&path, readme).map_err(|e| io_error(&path, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iso9660::tests::{image, rec};

    #[test]
    // S-034, PL-018.
    fn an_image_whose_folders_share_an_extent_is_not_copied_without_end() {
        let base = std::env::temp_dir().join(format!("cr-extract-iso-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let tree = |name: &str, sectors: &[Vec<u8>]| {
            let path = base.join(name);
            fs::write(&path, image(sectors)).unwrap();
            let image = Image::open(&path).unwrap();
            let root = Node::Iso(image.root().clone());
            (Tree::Iso(image), root)
        };
        let copy = |(tree, root): (Tree, Node), quota: Quota| {
            let to = base.join("copy");
            let _ = fs::remove_dir_all(&to);
            tree.copy_tree(&root, &to, 0, &mut { quota })
        };
        let quota = |entries, bytes| Quota { entries, bytes };

        // Nine folders deep, each with two records for the next: 1,023.
        let doubling: Vec<Vec<u8>> = (0..9)
            .map(|i| [rec(b"A", 19 + i, 2048, true), rec(b"B", 19 + i, 2048, true)].concat())
            .chain([Vec::new()])
            .collect();
        let read = 1_023 * 2_048;
        assert!(copy(tree("shared.iso", &doubling), quota(1_023, read)).is_ok());
        assert!(copy(tree("shared.iso", &doubling), quota(1_022, read)).is_err());
        assert!(copy(tree("shared.iso", &doubling), quota(1_023, read - 1)).is_err());
        // A folder that holds itself.
        let looping = [rec(b"A", 18, 2048, true)];
        assert!(copy(tree("loop.iso", &looping), quota(1_000, 1 << 30)).is_err());
        // Two names of one file of 2,048 bytes.
        let files = [
            [
                rec(b"A.DAT", 19, 2048, false),
                rec(b"B.DAT", 19, 2048, false),
            ]
            .concat(),
            vec![7; 2048],
        ];
        assert!(copy(tree("files.iso", &files), quota(10, 6144)).is_ok());
        assert!(copy(tree("files.iso", &files), quota(10, 6143)).is_err());

        // A folder on the disk with a file that does not end.
        #[cfg(unix)]
        {
            let folder = base.join("folder");
            fs::create_dir_all(&folder).unwrap();
            std::os::unix::fs::symlink("/dev/zero", folder.join("zero.dat")).unwrap();
            let node = Node::Path(folder);
            assert!(copy((Tree::Folder, node), quota(10, 1 << 16)).is_err());
        }
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn copies_what_the_app_uses_from_a_folder() {
        let base = std::env::temp_dir().join(format!("cr-extract-test-{}", std::process::id()));
        let cd = base.join("cd");
        for dir in [
            "DATABASE",
            "USERDBAS",
            "TABLES/SUB",
            "PROGRAM",
            "HELP/X",
            "BITMAPS/PORTRAIT",
            "SOUNDS",
        ] {
            fs::create_dir_all(cd.join(dir)).unwrap();
        }
        for file in [
            "DATABASE/RACE.DAT",
            "DATABASE/RACE.DAT.bak",
            "USERDBAS/ALLOWEDU.DAT",
            "TABLES/SUB/DMG1.TBL",
            "PROGRAM/TSRP3.EXE",
            "PROGRAM/OTHER.DLL",
            "HELP/PHB.CNT",
            "HELP/PHB.HLP",
            "HELP/ROBOEX32.DLL",
            "BITMAPS/PORTRAIT/ELF.BMP",
            "SOUNDS/A.WAV",
        ] {
            fs::write(cd.join(file), file).unwrap();
        }
        let extraction = Extraction::probe(&cd).unwrap();
        assert_eq!(extraction.edition(), Edition::Expansion);
        let out = base.join("out");
        extraction.write(&out).unwrap();

        let mut found = Vec::new();
        fn walk(dir: &Path, base: &Path, found: &mut Vec<String>) {
            for e in fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                let rel = p.strip_prefix(base).unwrap().to_string_lossy();
                let rel = rel.replace('\\', "/");
                if p.is_dir() {
                    found.push(format!("{rel}/"));
                    walk(&p, base, found);
                } else {
                    found.push(rel);
                }
            }
        }
        walk(&out, &out, &mut found);
        found.sort();
        assert_eq!(
            found,
            [
                "Bitmaps/",
                "Bitmaps/PORTRAIT/",
                "Bitmaps/PORTRAIT/ELF.BMP",
                "Chars/",
                "Database/",
                "Database/RACE.DAT",
                "Help/",
                "Help/PHB.CNT",
                "Help/PHB.HLP",
                "Program/",
                "Program/TSRP3.EXE",
                "README.txt",
                "Tables/",
                "Tables/SUB/",
                "Tables/SUB/DMG1.TBL",
                "UserDbas/",
                "UserDbas/ALLOWEDU.DAT",
            ]
        );
        assert_eq!(
            fs::read_to_string(out.join("Tables/SUB/DMG1.TBL")).unwrap(),
            "TABLES/SUB/DMG1.TBL"
        );
        assert!(
            extraction.write(&out).is_err(),
            "an existing folder is kept"
        );
        assert!(matches!(
            Extraction::probe(&base.join("out/Chars")),
            Err(Error::NotAnInstallation(_))
        ));
        fs::remove_dir_all(base).unwrap();
    }

    /// A CD that cannot be written to is copied into the data folder once;
    /// opening it again opens the copy, with what was saved in it.
    #[test]
    fn a_read_only_cd_is_saved_into_one_local_copy() {
        let base = std::env::temp_dir().join(format!("cr-local-copy-{}", std::process::id()));
        let cd = base.join("cd");
        for dir in ["DATABASE", "USERDBAS", "CHARS", "PROGRAM"] {
            fs::create_dir_all(cd.join(dir)).unwrap();
        }
        for file in [
            "DATABASE/RACE.DAT",
            "USERDBAS/ALLOWEDU.DAT",
            "PROGRAM/TSRP3.EXE",
        ] {
            fs::write(cd.join(file), file).unwrap();
        }
        let data = base.join("share/corerules/data");

        let first = local_copy_in(&cd, &data).unwrap();
        assert_eq!(
            first,
            LocalCopy {
                path: data.clone(),
                made: true,
                moved: None
            }
        );
        fs::write(data.join("Chars/Saved.chr"), b"saved").unwrap();

        let again = local_copy_in(&cd, &data).unwrap();
        assert_eq!((again.path.as_path(), again.made), (data.as_path(), false));
        assert_eq!(fs::read(data.join("Chars/Saved.chr")).unwrap(), b"saved");

        // The data folder holding a Core Rules 2.0 package: the Expansion
        // takes it over, the 2.0 package moves aside, and the copy is
        // found the next time.
        fs::remove_dir_all(&data).unwrap();
        let core20 = base.join("core20");
        fs::create_dir_all(core20.join("Database")).unwrap();
        fs::create_dir_all(core20.join("UserDbas")).unwrap();
        Extraction::probe(&core20).unwrap().write(&data).unwrap();
        let replaced = local_copy_in(&cd, &data).unwrap();
        assert!(replaced.made);
        assert_eq!(replaced.path, data);
        assert_eq!(
            replaced.moved,
            Some(base.join("share/corerules/corerules-data-core20"))
        );
        assert!(!local_copy_in(&cd, &data).unwrap().made);
        fs::remove_dir_all(base).unwrap();
    }
}
