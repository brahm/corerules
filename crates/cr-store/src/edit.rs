//! Changing characters in place, in files both original programs can open.
//!
//! The original trusts what a character file stores and recomputes only
//! what derives from it (saving throws, hit point adjustments), so these
//! fields can change on their own. The character list (`Chars/index.chr`)
//! repeats the name and, in the Expansion, the player; the program never
//! refreshes an entry when it saves a character in place, so both are
//! updated here. Before a file is replaced its previous bytes are kept next to
//! it as `<file>.bak`, and the new file is written to a temporary name
//! first so a failed write never leaves half a character behind.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use cr_formats::character::{Character, CharacterIndex};

use cr_i18n::tr;

use crate::lists::CharacterLists;
use crate::treasure::Rand;
use crate::{Error, Installation, Result};

/// The editable details of a character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterDetails {
    pub name: String,
    pub player: String,
    pub social_class: String,
    /// Inches.
    pub height: u32,
    /// Pounds.
    pub weight: u32,
    /// Years.
    pub age: u32,
    /// Strength, Dexterity, Constitution, Intelligence, Wisdom and
    /// Charisma, each as the score and its two Skills & Powers
    /// subabilities (Stamina and Muscle for Strength). The racial
    /// adjustment is part of the score.
    pub abilities: [[u32; 3]; 6],
    /// 1 to 100 for a warrior with Strength 18, else 0.
    pub exceptional_strength: u32,
    /// Read only: with the Core Rules, the program keeps both subabilities
    /// equal to the score.
    pub skills_and_powers: bool,
    /// The portrait's folder and file name, both empty for none.
    pub portrait: [String; 2],
    pub alignment: String,
    pub male: bool,
    /// The kit's name, `None` for none.
    pub kit: String,
    /// The background event (Background…), `NONE` for none.
    pub background: String,
    /// The character history (Background…).
    pub history: String,
}

/// Ability scores the original accepts.
pub const ABILITY_RANGE: std::ops::RangeInclusive<u32> = 1..=25;

impl CharacterDetails {
    /// The character's details as stored.
    pub fn of(character: &Character) -> Self {
        let d = &character.data;
        Self {
            name: d.name.clone(),
            player: d.player.clone(),
            social_class: d.social_class.clone(),
            height: d.height,
            weight: d.weight,
            age: d.age,
            abilities: [
                d.strength,
                d.abilities[0],
                d.abilities[1],
                d.abilities[2],
                d.abilities[3],
                d.abilities[4],
            ],
            exceptional_strength: d.exceptional_strength,
            skills_and_powers: character.skills_and_powers(),
            portrait: d.unknown_0x1db8.clone(),
            alignment: d.alignment.clone(),
            male: d.unknown_0x163c != 0,
            kit: d.kit.clone(),
            background: d.unknown_0x90.clone(),
            history: d.unknown_0x94.clone(),
        }
    }

    /// Why the original would not accept these details, if it would not.
    pub fn problem(&self) -> Option<String> {
        if self.name.trim().is_empty() {
            return Some(tr("A character needs a name").into());
        }
        if self
            .abilities
            .iter()
            .flatten()
            .any(|v| !ABILITY_RANGE.contains(v))
        {
            return Some(tr("Ability scores go from 1 to 25").into());
        }
        if self.exceptional_strength > 100 {
            return Some(tr("Exceptional strength goes up to 100").into());
        }
        None
    }

    /// Stores the details in the character.
    pub fn apply(&self, character: &mut Character) {
        let d = &mut character.data;
        d.name.clone_from(&self.name);
        d.player.clone_from(&self.player);
        d.social_class.clone_from(&self.social_class);
        d.height = self.height;
        d.weight = self.weight;
        d.age = self.age;
        d.strength = self.abilities[0];
        d.abilities.copy_from_slice(&self.abilities[1..]);
        d.exceptional_strength = self.exceptional_strength;
        d.unknown_0x1db8.clone_from(&self.portrait);
        d.alignment.clone_from(&self.alignment);
        // The original writes 1 to 3 for a male; a male stays as stored.
        if !self.male {
            d.unknown_0x163c = 0;
        } else if d.unknown_0x163c == 0 {
            d.unknown_0x163c = 1;
        }
        d.kit.clone_from(&self.kit);
        d.unknown_0x90.clone_from(&self.background);
        d.unknown_0x94.clone_from(&self.history);
    }
}

impl Installation {
    /// Reads the character stored in `Chars/<file>`.
    pub fn character(&self, file: &str) -> Result<Character> {
        let relative = character_path(file)?;
        let data = self.read(&relative)?;
        Character::parse(&data).map_err(|source| Error::Format {
            path: relative.into(),
            source,
        })
    }

    /// Writes `details` into the character stored in `Chars/<file>` and its
    /// entry in the character list.
    pub fn save_character_details(&self, file: &str, details: &CharacterDetails) -> Result<()> {
        self.save_character(file, details, None)
    }

    /// Writes `details` and, when given, `lists` into the character stored
    /// in `Chars/<file>` and its entry in the character list.
    pub fn save_character(
        &self,
        file: &str,
        details: &CharacterDetails,
        lists: Option<&CharacterLists>,
    ) -> Result<()> {
        if let Some(problem) = details.problem() {
            return Err(Error::Invalid(problem));
        }
        let mut character = self.character(file)?;
        let before_kit = character.data.kit.clone();
        // Loaded once for the lists.
        let shared = match lists {
            Some(_) => Some((
                std::sync::Arc::new(self.creation_rules()?),
                std::sync::Arc::new(self.advance_rules()?),
            )),
            None => None,
        };
        details.apply(&mut character);
        // Abilities and combat choices spend the same character points, so
        // a refusal names what both need.
        if let Some(lists) = lists
            && let (Some(abilities), Some(combat)) = (&lists.abilities, &lists.combat)
            && let Some((creation, advance)) = &shared
        {
            let combat_rules = self.combat_rules_with(creation.clone(), advance.clone())?;
            let left = i64::from(character.data.unknown_0x1778[0])
                - self.ability_rules()?.spent(&character, abilities)
                - combat_rules.spent(&character, combat);
            if left < 0 {
                return Err(Error::Invalid(tr!(
                    "Not enough character points: the new abilities and combat choices \
                     need {more} more",
                    more = -left
                )));
            }
        }
        if let Some(abilities) = lists.and_then(|l| l.abilities.as_ref()) {
            self.ability_rules()?.apply(&mut character, abilities)?;
        }
        if let Some(magic) = lists.and_then(|l| l.kit_magic.as_ref()) {
            self.kit_magic_rules()?.apply(&mut character, magic);
        }
        // Weapon proficiencies cost points too, so a changed list goes
        // through the combat rules even with nothing else of theirs.
        if let Some(lists) = lists
            && let Some((creation, advance)) = &shared
            && (lists.combat.is_some()
                || lists.weapon_proficiencies != character.data.weapon_proficiencies)
        {
            let rules = self.combat_rules_with(creation.clone(), advance.clone())?;
            let combat = lists.combat.clone().unwrap_or_else(|| {
                let mut combat = rules.combat_of(&character);
                combat.weapons.clone_from(&lists.weapon_proficiencies);
                combat
            });
            rules.apply(&mut character, &combat)?;
        }
        if let Some(skills) = lists.and_then(|l| l.skills.as_ref()) {
            self.skill_rules()?.apply(
                &mut character,
                skills,
                &mut crate::create::Dice::default(),
            )?;
        }
        if let Some(lists) = lists {
            lists.apply(&mut character, &self.part_table()?)?;
            if !lists.new_classes.is_empty() {
                let table = self.class_table()?;
                for class in &lists.new_classes {
                    table.add(&mut character, class)?;
                }
            }
            if let Some(advancement) = &lists.advancement {
                advancement.apply(&mut character);
            }
            // Leaving Update Character's Name page applies the kit again.
            if let Some((creation, advance)) = &shared
                && character.version.starts_with("TSRP3")
            {
                let levels: Vec<u32> = advance
                    .levels(&character)?
                    .iter()
                    .map(|c| c.level)
                    .collect();
                creation.apply_kit(&mut character, &levels);
            }
        }
        // The index entry lists the levels joined with "/".
        let levels = match lists {
            Some(l) if !l.new_classes.is_empty() || l.advancement.is_some() => Some(
                self.advance_rules()?
                    .levels(&character)?
                    .iter()
                    .map(|c| c.level.to_string())
                    .collect::<Vec<_>>()
                    .join("/"),
            ),
            _ => None,
        };
        let format = |source| Error::Format {
            path: file.into(),
            source,
        };
        let bytes = character.to_bytes().map_err(format)?;

        let index_path = self
            .path("Chars/index.chr")
            .ok_or_else(|| Error::Invalid(tr("The character list is missing").into()))?;
        let mut index = self.characters()?;
        let entry = index
            .entries
            .iter_mut()
            .find(|e| e.file.eq_ignore_ascii_case(file))
            .ok_or_else(|| Error::Invalid(tr!("{file} is not in the character list", file)))?;
        entry.name.clone_from(&details.name);
        let added = lists.is_some_and(|l| !l.new_classes.is_empty());
        for line in &mut entry.details {
            if line.starts_with(PLAYER_LINE) {
                *line = format!("{PLAYER_LINE}{}", details.player);
            } else if details.kit != before_kit && line.starts_with(KIT_LINE) {
                *line = format!("{KIT_LINE}{}", details.kit);
            } else if added && line.starts_with(CLASS_LINE) {
                *line = format!("{CLASS_LINE}{}", character.data.class_title);
            } else if let Some(levels) = levels.as_ref().filter(|_| line.starts_with(LEVEL_LINE)) {
                *line = format!("{LEVEL_LINE}{levels}");
            }
        }
        // Update Character writes a fresh entry, whose kit line names the
        // new kit; an entry without one gets it when the kit changes.
        let kit_line = entry.details.iter().any(|l| l.starts_with(KIT_LINE));
        if !kit_line && entry.version > 1 && details.kit != before_kit {
            entry.details.push(format!("{KIT_LINE}{}", details.kit));
        }
        let index_bytes = index.to_bytes().map_err(format)?;
        // Both files are checked before either is replaced.
        Character::parse(&bytes).map_err(format)?;
        CharacterIndex::parse(&index_bytes).map_err(format)?;

        let path = self
            .path(&character_path(file)?)
            .ok_or_else(|| Error::Invalid(tr!("{file} not found", file)))?;
        replace(&path, &bytes)?;
        replace(&index_path, &index_bytes)
    }
}

/// The detail line of an Expansion index entry that names the player.
pub(crate) const PLAYER_LINE: &str = "Player's Name: ";
/// The detail lines of an index entry with the class title and the levels
/// joined with "/".
pub(crate) const CLASS_LINE: &str = "Class: ";
pub(crate) const LEVEL_LINE: &str = "Level: ";
/// The detail line of an Expansion index entry that names the kit.
pub(crate) const KIT_LINE: &str = "Kit: ";

/// The background events of the Background… dialog, "NONE" first, as the
/// program lists them (pushed at 0x54f66a, the list the NPC generator
/// draws from).
pub fn backgrounds(install: &Installation) -> Result<Vec<String>> {
    let image = crate::exe::Image::open(install, crate::treasure::Flavor::Expansion)?;
    let mut list = image.pushed_texts(0x54f66a, 0x800);
    if list.len() < BACKGROUNDS || list[0] != "NONE" {
        return Err(Error::Invalid(
            tr("The program's background events were not found").into(),
        ));
    }
    list.truncate(BACKGROUNDS);
    Ok(list)
}

/// "NONE" and the 20 events.
const BACKGROUNDS: usize = 21;

/// The event the Background… dialog's Select Randomly picks from
/// [`backgrounds`]: one of the 20, never "NONE" (0x616249).
pub fn random_background<'a>(rand: &mut Rand, backgrounds: &'a [String]) -> Option<&'a str> {
    let last = backgrounds.len().min(BACKGROUNDS) as i32 - 1;
    if last < 1 {
        return None;
    }
    let pick = crate::tables::range(rand, 1, last);
    backgrounds.get(pick as usize).map(String::as_str)
}

/// `Chars/<file>`, refusing names that would leave the folder.
pub(crate) fn character_path(file: &str) -> Result<String> {
    // A colon would make a drive-relative path on Windows (`c:x`).
    if file.is_empty() || file.contains(['/', '\\', ':']) || file.starts_with('.') {
        return Err(Error::Invalid(tr!(
            "{file} is not a character file name",
            file
        )));
    }
    Ok(format!("Chars/{file}"))
}

/// Keeps the current contents of `path` as `<path>.bak`, then replaces it
/// through a temporary file in the same folder.
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    write_through(&with_suffix(path, ".bak"), path, |out| {
        io::copy(&mut File::open(path)?, out).map(|_| ())
    })?;
    write_file(path, bytes)
}

/// Writes `bytes` at `path`, over a file that is there, through a
/// temporary file in the same folder: a write that fails half way leaves
/// the old file as it was instead of a truncated one, and no temporary
/// file beside it.
pub fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    write_through(path, path, |out| out.write_all(bytes))
}

/// Makes `path` from what `fill` writes, with the permissions of `like`
/// when it is there. The folder may come from someone else, with a
/// symbolic link in place of a file written here: the temporary file is
/// always a new one, and the rename takes the place of a link, so nothing
/// is written through it. A link in place of the folder is followed (D-060).
fn write_through(
    path: &Path,
    like: &Path,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<()> {
    let io = |path: &Path| {
        let path = path.to_path_buf();
        move |source| Error::Io { path, source }
    };
    let temporary = with_suffix(path, ".tmp");
    // One left by a write that was cut short, or a link: the link goes,
    // not what it points at.
    let _ = fs::remove_file(&temporary);
    let mut out = File::create_new(&temporary).map_err(io(&temporary))?;
    // Windows gives a new file the permissions of its folder.
    #[cfg(unix)]
    if let Ok(kept) = fs::metadata(like) {
        // A disk without permissions (FAT) refuses them; the file is good.
        let _ = out.set_permissions(kept.permissions());
    }
    #[cfg(not(unix))]
    let _ = like;
    let filled = fill(&mut out).map_err(io(&temporary));
    // Closed first: Windows does not rename an open file.
    drop(out);
    let written = filled.and_then(|()| fs::rename(&temporary, path).map_err(io(path)));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// The path with `suffix` added to its file name.
pub(crate) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURES: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/characters"
    );

    #[test]
    fn a_whole_file_is_written_through_a_temporary_name() {
        let dir = std::env::temp_dir().join(format!("cr-edit-whole-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("party.xpx");
        write_file(&path, b"first").unwrap();
        write_file(&path, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert_eq!(
            fs::read_dir(&dir).unwrap().count(),
            1,
            "no temporary file left"
        );
        // A write that fails (the target is a folder) leaves none either.
        let folder = dir.join("folder.xpx");
        fs::create_dir(&folder).unwrap();
        assert!(write_file(&folder, b"third").is_err());
        assert_eq!(
            fs::read_dir(&dir).unwrap().count(),
            2,
            "no temporary file left after a failure"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    /// Every name a save writes is a link to a file outside the folder,
    /// as an archive unpacked with its links could bring them.
    #[cfg(unix)]
    #[test]
    // S-033, PL-018.
    fn a_planted_link_is_replaced_and_not_followed() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let base = std::env::temp_dir().join(format!("cr-edit-links-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let dir = base.join("Chars");
        fs::create_dir_all(&dir).unwrap();
        let outside = base.join("outside.txt");
        fs::write(&outside, b"mine").unwrap();
        let path = dir.join("index.chr");
        fs::write(&path, b"old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        for name in ["index.chr.bak", "index.chr.tmp", "index.chr.bak.tmp"] {
            symlink(&outside, dir.join(name)).unwrap();
        }

        replace(&path, b"new").unwrap();
        assert_eq!(fs::read(&outside).unwrap(), b"mine");
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read(dir.join("index.chr.bak")).unwrap(), b"old");
        for name in ["index.chr", "index.chr.bak"] {
            let meta = fs::symlink_metadata(dir.join(name)).unwrap();
            assert!(meta.is_file(), "{name} is still a link");
            assert_eq!(meta.permissions().mode() & 0o777, 0o600, "{name}");
        }
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2, "no temporary file");

        // A new file, at a name that is a link to nothing.
        let missing = base.join("made.txt");
        symlink(&missing, dir.join("new.dat")).unwrap();
        write_file(&dir.join("new.dat"), b"new").unwrap();
        assert!(!missing.exists());
        assert_eq!(fs::read(dir.join("new.dat")).unwrap(), b"new");
        fs::remove_dir_all(base).unwrap();
    }

    /// A user may keep a folder of the installation elsewhere, such as a
    /// synced one, and link it: saves go there and the link stays.
    #[cfg(unix)]
    #[test]
    // D-060.
    fn a_link_in_place_of_the_folder_is_followed() {
        let base = std::env::temp_dir().join(format!("cr-edit-folder-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let synced = base.join("synced");
        fs::create_dir_all(&synced).unwrap();
        fs::write(synced.join("index.chr"), b"old").unwrap();
        let chars = base.join("Chars");
        std::os::unix::fs::symlink(&synced, &chars).unwrap();

        replace(&chars.join("index.chr"), b"new").unwrap();
        assert_eq!(fs::read(synced.join("index.chr")).unwrap(), b"new");
        assert_eq!(fs::read(synced.join("index.chr.bak")).unwrap(), b"old");
        assert!(fs::symlink_metadata(&chars).unwrap().is_symlink());
        fs::remove_dir_all(base).unwrap();
    }

    fn copy_of_fixtures(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("cr-edit-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("Database")).unwrap();
        fs::create_dir_all(root.join("Chars")).unwrap();
        for file in ["index.chr", "90688519.dat", "90988519.dat"] {
            fs::copy(
                Path::new(FIXTURES).join(file),
                root.join("Chars").join(file),
            )
            .unwrap();
        }
        root
    }

    #[test]
    fn saving_changes_only_what_was_edited() {
        let root = copy_of_fixtures("save");
        let install = Installation::open(&root).unwrap();
        let before = install.character("90688519.dat").unwrap();
        let mut details = CharacterDetails::of(&before);
        details.name = "Borin Pedraforte II".into();
        details.player = "Someone Else".into();
        details.age = 70;
        details.abilities[2] = [15; 3];
        install
            .save_character_details("90688519.dat", &details)
            .unwrap();

        let after = install.character("90688519.dat").unwrap();
        assert_eq!(CharacterDetails::of(&after), details);
        let mut expected = before.clone();
        details.apply(&mut expected);
        assert_eq!(after, expected);

        let index = install.characters().unwrap();
        assert_eq!(index.entries[0].name, "Borin Pedraforte II");
        assert_eq!(index.entries[0].details[1], "Player's Name: Someone Else");
        assert_eq!(after.data.abilities[1], [15; 3]);
        assert_eq!(index.entries[1].name, "Lirael Folhaverde");
        let original = fs::read(Path::new(FIXTURES).join("90688519.dat")).unwrap();
        assert_eq!(
            fs::read(root.join("Chars/90688519.dat.bak")).unwrap(),
            original
        );
        assert!(!root.join("Chars/90688519.dat.tmp").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refuses_bad_input() {
        let root = copy_of_fixtures("refuse");
        let install = Installation::open(&root).unwrap();
        let mut details = CharacterDetails::of(&install.character("90988519.dat").unwrap());
        details.name = " ".into();
        assert!(
            install
                .save_character_details("90988519.dat", &details)
                .is_err()
        );
        details.name = "Lirael \u{263a}".into();
        assert!(
            install
                .save_character_details("90988519.dat", &details)
                .is_err()
        );
        details.name = "Lirael".into();
        details.abilities[0][1] = 26;
        assert!(
            install
                .save_character_details("90988519.dat", &details)
                .is_err()
        );
        assert!(install.character("../index.chr").is_err());
        let original = fs::read(Path::new(FIXTURES).join("90988519.dat")).unwrap();
        assert_eq!(fs::read(root.join("Chars/90988519.dat")).unwrap(), original);
        fs::remove_dir_all(root).unwrap();
    }
}
