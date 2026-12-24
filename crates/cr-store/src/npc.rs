//! The NPC generator of the Expansion (`CNPCGeneration`, Tsrp3 0x4bf418):
//! Create NPC, Ability Scores…, Create Multiple NPCs and the NPC packages
//! of generated encounters.
//!
//! Generation reproduces the original for a given seed: it draws from the
//! MSVC `rand()` ([`Rand`]) in the same order, one stage after the other
//! (document constructor, name, abilities, alignment, kit, social class,
//! background, height/weight/age, money, nonweapon and weapon
//! proficiencies, languages, hit points, equipment, spells, psionics).
//! Core Rules and Player's Option follow the original. Where the original
//! itself fails (a kit item missing from the database, a priest spell list
//! that runs out) or the data lacks a part, generation skips the step and
//! says so in the result's `messages`.
//!
//! NPCs are made in the Expansion only: a Core Rules 2.0 installation is
//! opened read-only and its content is imported into the Expansion, so
//! [`Installation::npc_rules`] refuses one.
//!
//! ```no_run
//! # fn main() -> cr_store::Result<()> {
//! use cr_store::npc::{NpcOptions, Rand};
//! let install = cr_store::Installation::open("/path/to/AD&D Core Rules 2.0")?;
//! let rules = install.npc_rules()?;
//! let mut rand = Rand::seeded(628);
//! let npc = rules.generate(&mut rand, "Human", &[("Fighter".into(), 5)], &NpcOptions::default())?;
//! let file = install.save_npc(&npc, "")?;
//! # Ok(())
//! # }
//! ```

mod build;
pub(crate) mod data;
mod equip;
pub(crate) mod magic;
mod names;
mod prof;
pub(crate) use prof::{BROAD_SWORDS, broad_has_tight};
mod program;
mod rogue;
pub(crate) mod state;
mod texts;

use std::collections::HashMap;
use std::fs;
use std::sync::Mutex;

use cr_formats::character::{
    CORE20_VERSION, Character, CharacterEntry, CharacterIndex, EXPANSION_VERSION, EntryExtra,
};

use cr_i18n::{tr, tr_noop};

use crate::create::{INDEX_SCHEMA, new_file_name};
use crate::edit::{CLASS_LINE, LEVEL_LINE, PLAYER_LINE, replace, write_file};
use crate::encounter::flavor_of;
use crate::lists::PartTable;
pub use crate::treasure::{Flavor, Rand};
use crate::{Error, Installation, Result};
use cr_formats::race::Race;
use data::{Data, PartExt};
use state::{Gen, Opt};

/// What lasts between the NPCs of one session: the kit lists the spell
/// stage filters in place (kit +0x230 and +0x208, 0x4df3ec), by kit.
#[derive(Debug, Default)]
pub(crate) struct Session {
    kit_lists: Mutex<HashMap<usize, KitLists>>,
}

/// A kit's lists +0x230 (minor spheres added) and +0x208 (major spheres
/// to pick from) as the spell stage left them.
type KitLists = (Vec<String>, Vec<String>);

/// A group member's race and classes, and the message the original shows.
type Pick = (String, Vec<(String, i32)>, Option<String>);

impl Session {
    fn kit_lists(&self, kit: usize) -> Option<KitLists> {
        self.kit_lists
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&kit)
            .cloned()
    }

    fn set_kit_lists(&self, kit: usize, lists: KitLists) {
        self.kit_lists
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(kit, lists);
    }
}

/// What the item check reads of a character: its race (not the
/// subrace), its classes with their levels, its rules, its kit, the class
/// abilities of each class, its weapon proficiencies and the kit's focus
/// weapon (+0x1e1c).
#[derive(Debug, Clone, Default)]
pub struct ItemUser {
    pub race: String,
    pub classes: Vec<(String, i32)>,
    pub skills_and_powers: bool,
    pub kit: String,
    pub class_abilities: Vec<Vec<String>>,
    pub weapon_proficiencies: Vec<String>,
    pub focus_weapon: String,
}

/// Ability scores as the generator rolls them; the "Ability Scores…"
/// button rolls them alone and Create NPC can then keep them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Abilities {
    /// Str, Dex, Con, Int, Wis, Cha.
    pub scores: [i32; 6],
    /// 1 to 100 for 18/01 to 18/00, else 0.
    pub exceptional: i32,
    /// Player's Option subabilities per ability: (score + d, score - d),
    /// that is stamina/muscle, aim/balance, health/fitness,
    /// reason/knowledge, intuition/willpower, leadership/appearance.
    pub subabilities: [[i32; 2]; 6],
}

/// Choices of the Create NPC dialog.
#[derive(Debug, Clone, Default)]
pub struct NpcOptions {
    /// Player's Option (Skills & Powers) rules.
    pub players_option: bool,
    /// Scores to keep instead of rolling new ones (what "Ability
    /// Scores…" rolled).
    pub abilities: Option<Abilities>,
}

/// A generated NPC.
#[derive(Debug, Clone, PartialEq)]
pub struct Npc {
    /// The character, ready to save like a hand-made one.
    pub character: Character,
    /// Classes and levels it was made with.
    pub classes: Vec<(String, i32)>,
    /// Maximum hit points of the rolls (0x42e0ab).
    pub hit_points: i32,
    /// Where the generator took a fallback for an undecoded path, and the
    /// original's own messages.
    pub messages: Vec<String>,
}

/// The NPCs of one line of an encounter template.
#[derive(Debug, Clone, PartialEq)]
pub struct EncounterNpc {
    pub character: Character,
    pub count: i32,
    /// Maximum hit points of each individual.
    pub hit_points: Vec<i32>,
    pub messages: Vec<String>,
}

/// A choice of the New NPC Group dialog that may be "~Random".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Choice {
    #[default]
    Random,
    Name(String),
}

impl Choice {
    fn opt(&self) -> Opt {
        match self {
            Choice::Random => Opt::Random,
            Choice::Name(n) => Opt::Name(n.clone()),
        }
    }

    fn label(&self) -> &str {
        match self {
            Choice::Random => "~Random",
            Choice::Name(n) => n,
        }
    }
}

/// One line of the New NPC Group dialog (the options object 0x4e0f30
/// fills).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupOptions {
    /// How many NPCs, low to high.
    pub number: (i32, i32),
    /// A race or subrace name; `None` is "~Random".
    pub race: Option<String>,
    /// The class of each class group (warrior, rogue, priest, wizard,
    /// psionicist); `None` takes no class of that group.
    pub classes: [Option<Choice>; 5],
    /// "~Random" class with "Allowed" (+0x5c): one of the race's
    /// `AllowedU.dat` combinations instead of `classes`.
    pub allowed_combination: bool,
    pub kit: Choice,
    pub alignment: Choice,
    /// Level ranges per class group, in the order of `classes`.
    pub levels: [(i32, i32); 5],
    pub players_option: bool,
}

impl Default for GroupOptions {
    fn default() -> Self {
        Self {
            number: (1, 1),
            race: None,
            classes: Default::default(),
            allowed_combination: true,
            kit: Choice::Random,
            alignment: Choice::Random,
            levels: [(1, 1); 5],
            players_option: false,
        }
    }
}

/// The class groups' names in the order of [`GroupOptions::classes`].
const GROUP_NAMES: [&str; 5] = [
    tr_noop!("Warrior"),
    tr_noop!("Rogue"),
    tr_noop!("Priest"),
    tr_noop!("Wizard"),
    tr_noop!("Psionicist"),
];

/// A class combo's "~Random" in Group NPCs.
const GROUP_RANDOM: &str = "~Random";

/// 0x4e3e6a: whether a kit's classes fit the dialog's class texts (in
/// the order of [`GroupOptions::classes`]). A kit that names class
/// combinations takes one of them; otherwise it must not bar every
/// chosen class. As in the original, a "~Random" warrior class counts
/// as no class chosen.
fn kit_fits_classes(barred: &[String], kit: &data::Kit, classes: &[&str; 5]) -> bool {
    if !kit.combinations.is_empty() {
        let title = classes
            .iter()
            .copied()
            .filter(|c| !c.is_empty() && *c != GROUP_RANDOM)
            .collect::<Vec<_>>()
            .join("/");
        return kit
            .combinations
            .iter()
            .any(|t| *t == title || classes.contains(&t.as_str()));
    }
    if barred.is_empty() {
        return true;
    }
    let random = classes[0] == GROUP_RANDOM;
    classes
        .iter()
        .filter(|c| !c.is_empty() && !random)
        .any(|c| !barred.iter().any(|b| b == c))
}

impl GroupOptions {
    /// The class combos' texts (0x4e2bc4): "~Random" in all of them for
    /// an allowed combination, empty for a group without a class.
    fn class_texts(&self) -> [&str; 5] {
        self.classes.each_ref().map(|c| match c {
            _ if self.allowed_combination => GROUP_RANDOM,
            None => "",
            Some(Choice::Random) => GROUP_RANDOM,
            Some(Choice::Name(n)) => n.as_str(),
        })
    }

    /// Sorts lines as the dialog's list holds them (by [`Self::label`]).
    pub fn sort(lines: &mut [GroupOptions]) {
        lines.sort_by_cached_key(|l| crate::collate::sort_key(&l.label()));
    }

    /// The line as the dialog's list shows it (0x4e5a37); the list is
    /// sorted by this text and Create Group goes down the sorted list.
    pub fn label(&self) -> String {
        let (lo, hi) = self.number;
        let mut s = if lo == hi {
            format!("{hi} ")
        } else {
            format!("{lo} to {hi} ")
        };
        s += &format!("Race: {}   ", self.race.as_deref().unwrap_or("~Random"));
        // 0x4e5c5e: warrior, wizard, rogue, priest, psionicist.
        let class = if self.allowed_combination {
            "~Random".to_owned()
        } else {
            [0, 3, 1, 2, 4]
                .into_iter()
                .filter_map(|g| match &self.classes[g] {
                    None => None,
                    Some(Choice::Random) => Some(format!("~Random {}", GROUP_NAMES[g])),
                    Some(Choice::Name(n)) if n.is_empty() => None,
                    Some(Choice::Name(n)) => Some(n.clone()),
                })
                .collect::<Vec<_>>()
                .join("/")
        };
        s += &format!("Class: {class}   ");
        s += &format!("Kit: {}   ", self.kit.label());
        s += &format!("Alignment: {}   ", self.alignment.label());
        s
    }

    /// [`Self::label`] in the interface language, for showing the line;
    /// the list stays sorted by the untranslated label.
    pub fn display_label(&self) -> String {
        let random = tr("~Random");
        let (lo, hi) = self.number;
        let number = if lo == hi {
            hi.to_string()
        } else {
            tr!("{low} to {high}", low = lo, high = hi)
        };
        let class = if self.allowed_combination {
            random.to_owned()
        } else {
            [0, 3, 1, 2, 4]
                .into_iter()
                .filter_map(|g| match &self.classes[g] {
                    None => None,
                    Some(Choice::Random) => {
                        Some(tr!("~Random {group}", group = tr(GROUP_NAMES[g])))
                    }
                    Some(Choice::Name(n)) if n.is_empty() => None,
                    Some(Choice::Name(n)) => Some(n.clone()),
                })
                .collect::<Vec<_>>()
                .join("/")
        };
        let shown = |c: &Choice, translate: bool| match c {
            Choice::Random => random.to_owned(),
            Choice::Name(n) if translate => tr(n).to_owned(),
            Choice::Name(n) => n.clone(),
        };
        tr!(
            "{number} Race: {race}   Class: {class}   Kit: {kit}   Alignment: {alignment}",
            number,
            race = self.race.as_deref().unwrap_or(random),
            class,
            kit = shown(&self.kit, false),
            alignment = shown(&self.alignment, true)
        )
    }
}

/// Everything the NPC generator reads, and its session state.
#[derive(Debug)]
pub struct NpcRules {
    data: Data,
    parts: PartTable,
    flavor: Flavor,
    session: Session,
}

impl Installation {
    /// Loads the NPC generator's data. A Core Rules 2.0 installation has
    /// none: new NPCs follow the Expansion.
    pub fn npc_rules(&self) -> Result<NpcRules> {
        let flavor = flavor_of(self);
        if flavor == Flavor::Core20 {
            return Err(Error::Invalid(
                tr("Core Rules 2.0 installations are read-only: NPCs are made in the Expansion")
                    .into(),
            ));
        }
        Ok(NpcRules {
            data: Data::load(self, flavor)?,
            parts: self.part_table()?,
            flavor,
            session: Session::default(),
        })
    }

    /// Saves a generated NPC to the character list as an NPC (in `party`,
    /// which may be empty); returns its file name inside `Chars/`.
    pub fn save_npc(&self, npc: &Npc, party: &str) -> Result<String> {
        // As Manage Parties takes it (DDX_MaxChars).
        if party.chars().count() > crate::party::MAX_NAME {
            return Err(Error::Invalid(tr!(
                "A party name has at most {max} characters",
                max = crate::party::MAX_NAME
            )));
        }
        let format = |path: &str| {
            let path = path.to_owned();
            move |source| Error::Format {
                path: path.into(),
                source,
            }
        };
        // The party is also kept in the character (doc +0x1dc0): the
        // originals rebuild the list entry from it on Update NPC.
        let mut character = npc.character.clone();
        if let Some(lines) = character.data.unknown_0x1e68.as_mut() {
            lines[3] = party.into();
        }
        let bytes = character.to_bytes().map_err(format("NPC"))?;
        let chars = match self.path("Chars") {
            Some(dir) => dir,
            None => {
                let dir = self.root().join("Chars");
                fs::create_dir_all(&dir).map_err(|source| Error::Io {
                    path: dir.clone(),
                    source,
                })?;
                dir
            }
        };
        let mut index = self.characters()?;
        if index.schema == 0 {
            index.schema = INDEX_SCHEMA;
        }
        let file = new_file_name(&chars, &index);
        index.entries.push(npc_entry(npc, party, &file));
        let index_bytes = index.to_bytes().map_err(format("Chars/index.chr"))?;
        CharacterIndex::parse(&index_bytes).map_err(format("Chars/index.chr"))?;
        write_file(&chars.join(&file), &bytes)?;
        match self.path("Chars/index.chr") {
            Some(path) => replace(&path, &index_bytes)?,
            None => write_file(&chars.join("index.chr"), &index_bytes)?,
        }
        Ok(file)
    }
}

impl Installation {
    /// Convert to NPC (the Character Generator's button, which asks first:
    /// "This will move the selected Player Character to the NPC List in the
    /// DM Toolkit"): sets the NPC mark of the character in `Chars/<file>`
    /// (data +0x1da4) and of its list entry (+0x24, and +0x28 as for an
    /// NPC). Like the original, the character is saved under a new name and
    /// the old file deleted; the entry keeps its place and its details.
    /// Returns the new file name.
    pub fn convert_to_npc(&self, file: &str) -> Result<String> {
        let mut character = self.character(file)?;
        character.data.unknown_0x1da4 = 1;
        let format = |source| Error::Format {
            path: file.into(),
            source,
        };
        let bytes = character.to_bytes().map_err(format)?;
        if self.path("Chars/index.chr").is_none() {
            return Err(Error::Invalid(tr("The character list is missing").into()));
        }
        let chars = self.chars_folder()?;
        let mut index = self.characters()?;
        let new = new_file_name(&chars, &index);
        let entry = index
            .entries
            .iter_mut()
            .find(|e| e.file.eq_ignore_ascii_case(file))
            .ok_or_else(|| Error::Invalid(tr!("{file} is not in the character list", file)))?;
        entry.file.clone_from(&new);
        entry.unknown_0x24 = 1;
        entry.flag_0x28 = 1;
        let index_bytes = index.to_bytes().map_err(format)?;
        Character::parse(&bytes).map_err(format)?;
        CharacterIndex::parse(&index_bytes).map_err(format)?;
        let old = self
            .path(&format!("Chars/{file}"))
            .ok_or_else(|| Error::Invalid(tr!("{file} not found", file)))?;
        write_file(&chars.join(&new), &bytes)?;
        self.write_index(&index_bytes)?;
        fs::remove_file(&old).map_err(|source| Error::Io { path: old, source })?;
        Ok(new)
    }

    /// Convert to Character: clears the NPC mark of the character in
    /// `Chars/<file>` (data +0x1da4) and of its list entry (+0x24).
    pub fn convert_to_character(&self, file: &str) -> Result<()> {
        let mut character = self.character(file)?;
        character.data.unknown_0x1da4 = 0;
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
        entry.unknown_0x24 = 0;
        let index_bytes = index.to_bytes().map_err(format)?;
        Character::parse(&bytes).map_err(format)?;
        CharacterIndex::parse(&index_bytes).map_err(format)?;
        let path = self
            .path(&format!("Chars/{file}"))
            .ok_or_else(|| Error::Invalid(tr!("{file} not found", file)))?;
        replace(&path, &bytes)?;
        replace(&index_path, &index_bytes)
    }
}

/// The character list entry of an NPC (+0x24 set, the party in +0x2c).
fn npc_entry(npc: &Npc, party: &str, file: &str) -> CharacterEntry {
    let c = &npc.character;
    let levels = npc
        .classes
        .iter()
        .map(|(_, l)| l.to_string())
        .collect::<Vec<_>>()
        .join("/");
    let race = format!("Race: {}", c.data.race);
    let class = format!("{CLASS_LINE}{}", c.data.class_title);
    let level = format!("{LEVEL_LINE}{levels}");
    if c.version == CORE20_VERSION {
        CharacterEntry {
            name: c.data.name.clone(),
            file: file.into(),
            race: c.data.race.clone(),
            version: 1,
            extra: None,
            unknown_0x24: 1,
            flag_0x28: 1,
            details: vec!["Core Rules".into(), race, class, level],
        }
    } else {
        CharacterEntry {
            name: c.data.name.clone(),
            file: file.into(),
            race: c.data.race.clone(),
            version: 3,
            extra: Some(EntryExtra {
                unknown: 8,
                unknown_0x2c: party.into(),
            }),
            unknown_0x24: 1,
            flag_0x28: 1,
            details: vec![
                "Core Rules".into(),
                PLAYER_LINE.into(),
                format!("Party: {party}"),
                race,
                class,
                level,
                format!("Kit: {}", c.data.kit),
            ],
        }
    }
}

impl NpcRules {
    /// Race and subrace names, in database order.
    pub fn races(&self) -> Vec<String> {
        self.data.races.iter().map(|r| r.name.clone()).collect()
    }

    /// Class names, in database order.
    pub fn classes(&self) -> Vec<String> {
        self.data.classes.iter().map(|c| c.name.clone()).collect()
    }

    /// The classes of a class group (warrior, rogue, priest, wizard,
    /// psionicist: the order of [`GroupOptions::classes`]), in database
    /// order.
    pub fn group_classes(&self, group: usize) -> Vec<String> {
        self.data
            .classes
            .iter()
            .filter(|c| c.group == group as i32)
            .map(|c| c.name.clone())
            .collect()
    }

    /// Kit names (the Character Kits parts), in database order.
    pub fn kits(&self) -> Vec<String> {
        self.data.parts[data::KITS]
            .iter()
            .map(|p| p.head.name.clone())
            .collect()
    }

    /// The nine alignments, as the program names them.
    pub fn alignments(&self) -> Vec<String> {
        state::ALIGNMENTS
            .iter()
            .map(|a| self.data.t(a.0).to_owned())
            .collect()
    }

    /// The program's message when no class is given.
    pub fn no_class_message(&self) -> String {
        self.data.t(texts::NO_CLASS).to_owned()
    }

    /// The lowest and highest score of each ability the race's NPCs may
    /// have: its limits with its adjustments, as the generator keeps a
    /// roll (0x4bfd74); the whole 1 to 25 for a race it does not know.
    pub fn ability_range(&self, race: &str) -> [(i32, i32); 6] {
        let Some(r) = self.data.race(race).map(|i| &self.data.races[i]) else {
            return [(1, 25); 6];
        };
        std::array::from_fn(|i| {
            let [lo, hi] = r.ability_limits[i];
            let adjust = r.ability_adjustments[i];
            if hi <= 0 {
                return (1, 25);
            }
            (state::clamp125(lo + adjust), state::clamp125(hi + adjust))
        })
    }

    /// Whether the race's NPCs with 18 Strength roll exceptional
    /// Strength (0x4bfd74).
    pub fn exceptional_strength(&self, race: &str) -> bool {
        self.data
            .race(race)
            .is_some_and(|i| self.data.races[i].unknown_0x40 != 0)
    }

    /// Race names the "Select from Standard races" choice offers.
    pub fn standard_races(&self) -> Vec<String> {
        self.data
            .races
            .iter()
            .filter(|r| r.unknown_0x1e0[1] != 0)
            .map(|r| r.name.clone())
            .collect()
    }

    /// The races Group NPCs' "Standard" choice offers (0x4e09ad, filled
    /// by 0x4790c1): under Player's Option the standard races; under the
    /// Core Rules the races marked for them, a subrace by its parent
    /// race's name.
    pub fn group_standard_races(&self, players_option: bool) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for r in &self.data.races {
            let name = if players_option {
                if r.unknown_0x1e0[1] == 0 {
                    continue;
                }
                &r.name
            } else if r.unknown_0x1e0[0] == 0 {
                continue;
            } else if r.unknown_0x184 != 0 {
                &r.unknown_0x188
            } else {
                &r.name
            };
            if !out.contains(name) {
                out.push(name.clone());
            }
        }
        out
    }

    /// The kits Group NPCs offers for a line (0x4e15d3): those of its
    /// rules, and with `standard` only those its alignment, race and
    /// classes may take.
    pub fn group_kits(&self, standard: bool, options: &GroupOptions) -> Vec<String> {
        let d = &self.data;
        let align_flag = match &options.alignment {
            Choice::Random => None,
            Choice::Name(a) => Some(
                state::ALIGNMENTS
                    .iter()
                    .find(|x| d.t(x.0) == a)
                    .map_or(99, |x| x.1),
            ),
        };
        let classes = options.class_texts();
        d.parts[data::KITS]
            .iter()
            .zip(&d.kits)
            .filter(|(p, kit)| {
                let Some(kit) = kit else { return false };
                if !kit.flag(if options.players_option { 0x74 } else { 0x73 }) {
                    return false;
                }
                if !standard {
                    return true;
                }
                if align_flag.is_some_and(|f| !kit.flag(f)) {
                    return false;
                }
                if let Some(race) = &options.race {
                    let allowed = kit.sa(0x10);
                    if !allowed.is_empty() && !allowed.contains(race) {
                        return false;
                    }
                    if kit.sa(0xa8).contains(race) {
                        return false;
                    }
                }
                p.head.name == "None" || kit_fits_classes(p.sa(0x82c), kit, &classes)
            })
            .map(|(p, _)| p.head.name.clone())
            .collect()
    }

    /// The alignments Group NPCs' "Allowed" choice offers for a line
    /// (0x4e1cc3): those every chosen class allows, less those its race
    /// or kit bars; all nine when a class is "~Random".
    pub fn group_alignments(&self, options: &GroupOptions) -> Vec<String> {
        let d = &self.data;
        let names = self.alignments();
        let classes = options.class_texts();
        let chosen: Vec<&str> = classes.iter().copied().filter(|c| !c.is_empty()).collect();
        if chosen.contains(&GROUP_RANDOM) {
            return names;
        }
        let mut count = [0i32; 9];
        for name in &chosen {
            let Some(k) = d.class(name).map(|i| &d.classes[i]) else {
                continue;
            };
            for a in k.sa(0xa0) {
                if let Some(i) = names.iter().position(|n| n == a) {
                    count[i] += 1;
                }
            }
        }
        // The race's Alignment page by index of `unknown_0x190` (0 is
        // "Any"), in the order of the alignments.
        const RACE: [usize; 9] = [5, 6, 4, 8, 9, 7, 1, 3, 2];
        if let Some(r) = options
            .race
            .as_deref()
            .and_then(|r| d.race(r))
            .map(|i| &d.races[i])
            && r.unknown_0x190[0] == 0
        {
            for (n, &i) in count.iter_mut().zip(&RACE) {
                if r.unknown_0x190[i] == 0 {
                    *n = 0;
                }
            }
        }
        if let Choice::Name(kit) = &options.kit
            && let Some(kit) = d.find_kit(kit)
        {
            for (n, a) in count.iter_mut().zip(&state::ALIGNMENTS) {
                if !kit.flag(a.1) {
                    *n -= 1;
                }
            }
        }
        names
            .into_iter()
            .zip(count)
            .filter(|&(_, n)| n == chosen.len() as i32)
            .map(|(a, _)| a)
            .collect()
    }

    /// The class combinations `AllowedU.dat` gives a race (a subrace
    /// uses its parent race's), in the warrior, rogue, priest, wizard,
    /// psionicist order of each combination. Empty when the file has
    /// nothing for the race.
    pub fn class_options(&self, race: &str) -> Vec<Vec<String>> {
        let d = &self.data;
        let mut name = race;
        if let Some(r) = d.race(race).map(|i| &d.races[i])
            && r.unknown_0x184 != 0
            && d.race(&r.unknown_0x188).is_some()
        {
            name = &r.unknown_0x188;
        }
        let mut options: Vec<Vec<String>> = Vec::new();
        for combination in d.allowed.get(name).into_iter().flatten() {
            let classes: Vec<String> = combination
                .iter()
                .filter(|c| !c.is_empty())
                .cloned()
                .collect();
            if !classes.is_empty() && !options.contains(&classes) {
                options.push(classes);
            }
        }
        options
    }

    /// Which program the rules were read from.
    pub fn flavor(&self) -> Flavor {
        self.flavor
    }

    /// Why the character may not use the item, as the original's Equipment
    /// page says when an item is bought or moved to the items worn or
    /// readied (0x43d7bc, 0x5e43f9); `None` when it may, or when the item
    /// or a class is not in the databases. `create` is New Character,
    /// which also checks the kit's armor at the start. The original lets
    /// the user ignore the message.
    pub fn item_problem(&self, user: &ItemUser, item: &str, create: bool) -> Option<String> {
        let part = self.data.find(item)?;
        let mut rand = Rand::seeded(0);
        let session = Session::default();
        let mut g = Gen::new(
            &self.data,
            &mut rand,
            &session,
            &user.race,
            &user.classes,
            user.skills_and_powers,
        )
        .ok()?;
        g.kit_idx = self.data.part_exact(data::KITS, &user.kit);
        g.kit_name.clone_from(&user.kit);
        g.class_abilities = user
            .class_abilities
            .iter()
            .map(|names| {
                names
                    .iter()
                    .filter_map(|n| self.data.find_in(data::CLASS_ABILITIES, n))
                    .collect()
            })
            .collect();
        g.set_ability_flags();
        g.weapon_list.clone_from(&user.weapon_proficiencies);
        g.focus_weapon.clone_from(&user.focus_weapon);
        let message = match g.restricted(part, create) {
            0x1e => tr("This item cannot be used by this character class."),
            0x1f => tr("This item cannot be used by this race."),
            0x20 => tr("Only melee weapons can be used by this character."),
            0x21 => tr("Only weapons available to clerics can be used by this character."),
            0x22 => tr("Only weapons available to thieves can be used by this character."),
            0x24 => tr("No miscellaneous magic can be used by this character."),
            0x25 => tr("No poitions, oils or scrolls can be used by this character."),
            0x26 => tr("No magic armor or weapons can be used by this character."),
            0x27 => tr("No magic armor can be used by this character."),
            0x28 => tr("This armor cannot be used by this character."),
            0x29 => tr("Your kit does not allow the use of this item."),
            _ => return None,
        };
        Some(message.into())
    }

    fn version(&self) -> &'static str {
        match self.flavor {
            Flavor::Core20 => CORE20_VERSION,
            Flavor::Expansion => EXPANSION_VERSION,
        }
    }

    fn start<'a>(
        &'a self,
        rand: &'a mut Rand,
        race: &str,
        classes: &[(String, i32)],
        options: &NpcOptions,
    ) -> Result<Gen<'a>> {
        Gen::new(
            &self.data,
            rand,
            &self.session,
            race,
            classes,
            options.players_option,
        )
    }

    /// The constructor, name and abilities (or the kept ones).
    fn front(&self, g: &mut Gen, options: &NpcOptions) {
        g.identity();
        match options.abilities {
            Some(a) => {
                g.ab = a.scores;
                g.exc = a.exceptional;
                g.subs = a.subabilities;
            }
            None => g.roll_abilities(),
        }
    }

    fn stages(g: &mut Gen) {
        g.st_alignment();
        g.st_kit();
        g.st_social();
        g.st_background();
        g.st_physical();
        g.st_money();
        g.st_nwp();
        g.st_traits();
        g.st_wp();
        g.st_lang2();
        g.st_hp();
        g.st_rogue();
        g.st_equip();
        g.st_spells();
        g.st_psionics();
    }

    fn finish(&self, mut g: Gen, classes: &[(String, i32)]) -> Result<Npc> {
        let hit_points = g.max_hp();
        let character = g.character(&self.parts, self.version())?;
        Ok(Npc {
            character,
            classes: classes.to_vec(),
            hit_points,
            messages: g.messages,
        })
    }

    /// A name for a character of the subrace (or race) and sex, as the
    /// Name page of New Character makes one (0x4b9da3): when it opens with
    /// no name (0x5bc584), and from the button beside the name (0x5beac5,
    /// with the sex the page shows).
    pub fn random_name(&self, rand: &mut Rand, subrace: &str, male: bool) -> String {
        names::Namer {
            program: &self.data.program,
            r: rand,
        }
        .make_name(subrace, male)
    }

    /// Create NPC (0x4bf418) for a race (or subrace) and classes with
    /// their levels.
    pub fn generate(
        &self,
        rand: &mut Rand,
        race: &str,
        classes: &[(String, i32)],
        options: &NpcOptions,
    ) -> Result<Npc> {
        let mut g = self.start(rand, race, classes, options)?;
        self.front(&mut g, options);
        Self::stages(&mut g);
        self.finish(g, classes)
    }

    /// Ability Scores… : the generator up to the abilities (constructor,
    /// name, abilities). [`generate`](Self::generate) with these in
    /// [`NpcOptions::abilities`] keeps them.
    pub fn roll_abilities_only(
        &self,
        rand: &mut Rand,
        race: &str,
        classes: &[(String, i32)],
        options: &NpcOptions,
    ) -> Result<Abilities> {
        let mut g = self.start(rand, race, classes, options)?;
        let options = NpcOptions {
            abilities: None,
            ..options.clone()
        };
        self.front(&mut g, &options);
        Ok(Abilities {
            scores: g.ab,
            exceptional: g.exc,
            subabilities: g.subs,
        })
    }

    /// One NPC of an encounter template line (0x65351a and 0x41adb5):
    /// the target document, the generator, then `count` (rolled after the
    /// character for "and"/"or" lines) and every individual's hit points.
    pub fn encounter_npc(
        &self,
        rand: &mut Rand,
        race: &str,
        classes: &[(String, i32)],
        count: impl FnOnce(&mut Rand) -> i32,
    ) -> Result<EncounterNpc> {
        let options = NpcOptions::default();
        let mut g = self.start(rand, race, classes, &options)?;
        // CCharacterDocNew of the package (0x59c290).
        g.char_ctor();
        self.front(&mut g, &options);
        Self::stages(&mut g);
        let n = count(g.r).max(1);
        let mut hit_points = Vec::new();
        for _ in 0..n {
            // 0x42d888 then 0x42e0ab per individual; the character keeps
            // the last rolls.
            g.st_hp();
            hit_points.push(g.max_hp());
        }
        let character = g.character(&self.parts, self.version())?;
        Ok(EncounterNpc {
            character,
            count: n,
            hit_points,
            messages: g.messages,
        })
    }

    /// Create Multiple NPCs (0x4e3480) for one group line.
    pub fn generate_group(&self, rand: &mut Rand, options: &GroupOptions) -> Result<Vec<Npc>> {
        let (lo, hi) = options.number;
        let n = if lo <= hi && hi >= 1 {
            between(rand, lo, hi)
        } else {
            1
        };
        let mut out = Vec::new();
        for _ in 0..n {
            // The target document (0x59c290).
            between(rand, 0, 3);
            between(rand, 0, 3);
            let (race, classes, message) = self.group_pick(rand, options)?;
            let npc_options = NpcOptions {
                players_option: options.players_option,
                abilities: None,
            };
            let mut g = self.start(rand, &race, &classes, &npc_options)?;
            g.set_options(options.kit.opt(), options.alignment.opt());
            self.front(&mut g, &npc_options);
            Self::stages(&mut g);
            let mut npc = self.finish(g, &classes)?;
            if let Some(m) = message {
                npc.messages.insert(0, m);
            }
            out.push(npc);
        }
        Ok(out)
    }

    /// Create Group (0x4e3480) with several lines: the lines in the order
    /// the dialog's sorted list holds them ([`GroupOptions::label`]).
    pub fn generate_groups(&self, rand: &mut Rand, lines: &[GroupOptions]) -> Result<Vec<Npc>> {
        let mut sorted: Vec<&GroupOptions> = lines.iter().collect();
        sorted.sort_by_cached_key(|l| crate::collate::sort_key(&l.label()));
        let mut out = Vec::new();
        for line in sorted {
            out.extend(self.generate_group(rand, line)?);
        }
        Ok(out)
    }

    /// 0x4be9c0: the race (0x4d1f99) and the classes with their levels
    /// (0x4d21c3).
    fn group_pick(&self, rand: &mut Rand, options: &GroupOptions) -> Result<Pick> {
        let d = &self.data;
        if d.races.is_empty() || d.classes.is_empty() {
            return Err(Error::Invalid(
                tr("the databases have no races or classes").into(),
            ));
        }
        // 0x4d1f99: "~Random" draws over every race and subrace.
        let random_race =
            |rand: &mut Rand| &d.races[between(rand, 0, d.races.len() as i32 - 1) as usize];
        let mut r = match &options.race {
            None => random_race(rand),
            Some(name) => d
                .race(name)
                .map(|i| &d.races[i])
                .ok_or_else(|| Error::Invalid(tr!("no race named {name}", name)))?,
        };
        if options.allowed_combination || options.classes.iter().all(Option::is_none) {
            // The combination branch takes a subrace's parent race.
            if r.unknown_0x184 != 0
                && let Some(i) = d.race(&r.unknown_0x188)
            {
                r = &d.races[i];
            }
            return Ok(self.group_combination(rand, r, &options.levels));
        }
        // Every group draws its level when its range is valid; the level
        // runs on otherwise.
        let mut out: Vec<(String, i32)> = Vec::new();
        let mut lvl = 1;
        for (g, (choice, &(lo, hi))) in options.classes.iter().zip(&options.levels).enumerate() {
            if lo <= hi && hi > 0 {
                lvl = between(rand, lo, hi);
            }
            match choice {
                None => {}
                Some(Choice::Name(n)) if n.is_empty() => {}
                Some(Choice::Name(n)) => out.push((n.clone(), lvl)),
                Some(Choice::Random) => {
                    // 0x4729ec: the classes of the group, in list order.
                    let list: Vec<&str> = d
                        .classes
                        .iter()
                        .filter(|k| k.group == g as i32)
                        .map(|k| k.name.as_str())
                        .collect();
                    if !list.is_empty() {
                        let i = between(rand, 0, list.len() as i32 - 1) as usize;
                        out.push((list[i].to_owned(), lvl));
                    }
                }
            }
        }
        if options.race.is_none() {
            // Up to 30 tries for a race whose combinations (0x47c830)
            // hold the title; the 30th draw is kept as it is.
            let title = out
                .iter()
                .map(|c| c.0.as_str())
                .collect::<Vec<_>>()
                .join("/");
            for _ in 0..30 {
                if self.race_combinations(r).contains(&title) {
                    break;
                }
                r = random_race(rand);
            }
        }
        if out.is_empty() {
            out.push((d.classes[0].name.clone(), 1));
        }
        Ok((r.name.clone(), out, None))
    }

    /// 0x4d21c3, combination branch: one of the race's `AllowedU.dat`
    /// combinations, the levels drawn per group.
    fn group_combination(&self, rand: &mut Rand, r: &Race, levels: &[(i32, i32); 5]) -> Pick {
        let d = &self.data;
        let Some(combos) = d.allowed.get(&r.name).filter(|c| !c.is_empty()) else {
            return (
                r.name.clone(),
                vec![(d.classes[0].name.clone(), 1)],
                Some(tr!(
                    "Race/Class combination information unavailable for race: {race}",
                    race = r.name
                )),
            );
        };
        let h = &combos[between(rand, 0, combos.len() as i32 - 1) as usize];
        let mut out: Vec<(String, i32)> = Vec::new();
        let mut lvl = 1;
        for (name, &(lo, hi)) in h.iter().zip(levels) {
            if name.is_empty() {
                continue;
            }
            if out.is_empty() {
                if lo <= hi && hi > 0 {
                    lvl = between(rand, lo, hi);
                }
            } else if hi < lo || hi < 1 {
                lvl = 1;
            } else if !(lo <= lvl && lvl <= hi) {
                lvl = between(rand, lo, hi);
            }
            out.push((name.clone(), lvl));
        }
        (r.name.clone(), out, None)
    }

    /// 0x47c830: the titles of the race's `AllowedU.dat` combinations. A
    /// race without an entry gets one built by 0x47c91e: each class of
    /// its +0x1b8 list alone, then each multi-class object (+0x1cc); the
    /// program also saves that entry, which changes nothing later.
    fn race_combinations(&self, r: &Race) -> Vec<String> {
        let d = &self.data;
        let title = |slots: &[String; 5]| {
            slots
                .iter()
                .filter(|n| !n.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join("/")
        };
        if let Some(combos) = d.allowed.get(&r.name) {
            return combos.iter().map(title).collect();
        }
        // 0x689761: each named class goes to its group's slot, the first
        // of a group wins.
        let combine = |names: &[&str]| {
            let mut slots: [String; 5] = Default::default();
            for n in names {
                if let Some(k) = d.class(n).map(|i| &d.classes[i])
                    && (0..5).contains(&k.group)
                    && slots[k.group as usize].is_empty()
                {
                    slots[k.group as usize] = k.name.clone();
                }
            }
            title(&slots)
        };
        let mut out: Vec<String> = r.unknown_0x1b8.iter().map(|n| combine(&[n])).collect();
        for o in &r.multi_classes {
            if let cr_formats::Object::MultiClass(m) = o {
                // 0x68ad26: the class whose id (+0x10) is in a slot, the
                // last one of the list.
                let names: Vec<&str> = m
                    .classes
                    .iter()
                    .filter(|&&id| id != 0)
                    .filter_map(|&id| {
                        d.classes
                            .iter()
                            .rev()
                            .find(|k| k.v(0x10) == id)
                            .map(|k| k.name.as_str())
                    })
                    .collect();
                out.push(combine(&names));
            }
        }
        out
    }
}

/// `between(lo, hi)` (0x554d44).
fn between(rand: &mut Rand, lo: i32, hi: i32) -> i32 {
    let n = hi.wrapping_add(1).wrapping_sub(lo);
    if n < 1 {
        return 0;
    }
    (rand.rand() % n).wrapping_add(lo)
}

#[cfg(test)]
mod tests {
    use cr_formats::race::Race;
    use cr_formats::{ArchiveReader, Field};

    use super::data::Klass;
    use super::state::{It, inv_add};
    use super::*;

    fn race(name: &str) -> Race {
        let zeros = vec![0u8; 1 << 14];
        let mut r = Race::read(&mut ArchiveReader::new(&zeros)).unwrap();
        r.name = name.into();
        r.ability_limits = [[3, 18]; 6];
        r.physical = [60, 59, 2, 10, 140, 100, 6, 10, 15, 1, 4];
        r.movement = 12;
        r.languages = vec!["Common".into()];
        r.unknown_0x1e0 = [1, 1, 0];
        r
    }

    fn rules() -> NpcRules {
        let mut data = Data::empty();
        data.races = vec![race("Human"), race("Gnome")];
        // Stand-ins for the program's name tables (read from the
        // installation's program otherwise).
        let p = &mut data.program;
        p.set_name_key(4, "HUMAN");
        p.set_name_key(5, "GNOME");
        p.set_names((0x4b8b0b, 0x194), &["Abe", "Bo"]);
        p.set_names((0x4b8f34, 0x164), &["Cy"]);
        p.set_text(program::NORM, "Norm");
        p.set_text(texts::DAVID, "David");
        p.set_text(texts::NORMA, "Norma");
        p.set_text(texts::LOUISE, "Louise");
        let common = [
            (0x84, 10),
            (0x88, 9),
            (0x8c, 3),
            (0xc0, 3),
            (0xc4, 3),
            (0xd0, 2),
            (0xd4, 4),
            (0xd8, 3),
        ];
        let alignments: &[&str] = &["Lawful Good", "True Neutral"];
        let mut fighter = Klass::synthetic("Fighter", 0, &common, &[], &[(0xa0, alignments)]);
        fighter.c8 = 1;
        let mut mage = Klass::synthetic("Mage", 3, &common, &[], &[(0xa0, alignments)]);
        mage.wizard_caster = true;
        mage.slots = vec![[0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0]; 21];
        data.classes = vec![fighter, mage];
        NpcRules {
            data,
            parts: PartTable::default(),
            flavor: Flavor::Expansion,
            session: Session::default(),
        }
    }

    fn fighter(level: i32) -> Vec<(String, i32)> {
        vec![("Fighter".into(), level)]
    }

    #[test]
    fn generation_is_reproducible_and_saves_as_an_npc() {
        let rules = rules();
        let options = NpcOptions::default();
        let a = rules
            .generate(&mut Rand::seeded(42), "Human", &fighter(4), &options)
            .unwrap();
        let b = rules
            .generate(&mut Rand::seeded(42), "Human", &fighter(4), &options)
            .unwrap();
        assert_eq!(a, b);
        let d = &a.character.data;
        assert!(!d.name.is_empty());
        assert_eq!(d.race, "Human");
        assert_eq!(d.kit, "None");
        assert_eq!(d.unknown_0x1da4, 1);
        assert_eq!(d.class_title, "Fighter");
        assert_eq!(d.unknown_0x1618[0], 4000);
        assert!(["Lawful Good", "True Neutral"].contains(&d.alignment.as_str()));
        assert_eq!(d.unknown_0xc60[0].iter().filter(|&&h| h > 0).count(), 4);
        assert!(a.hit_points >= 4);
        let bytes = a.character.to_bytes().unwrap();
        assert_eq!(Character::parse(&bytes).unwrap(), a.character);
    }

    #[test]
    fn kept_abilities_are_not_rolled_again() {
        let rules = rules();
        let mut rand = Rand::seeded(5);
        let options = NpcOptions::default();
        let abilities = rules
            .roll_abilities_only(&mut rand, "Human", &fighter(1), &options)
            .unwrap();
        // Constructor (2 draws), name (1), 6 × 9 dice and the class bonus.
        assert_eq!(rand.calls(), 2 + 1 + 54 + 1);
        let keep = NpcOptions {
            abilities: Some(abilities),
            ..options
        };
        let npc = rules
            .generate(&mut rand, "Human", &fighter(1), &keep)
            .unwrap();
        let d = &npc.character.data;
        assert_eq!(d.strength[0] as i32, abilities.scores[0]);
        let rest: Vec<i32> = d.abilities.iter().map(|a| a[0] as i32).collect();
        assert_eq!(rest, abilities.scores[1..]);
    }

    #[test]
    fn undecoded_paths_fall_back_with_a_message() {
        let rules = rules();
        let npc = rules
            .generate(
                &mut Rand::seeded(1),
                "Human",
                &[("Mage".into(), 3)],
                &NpcOptions::default(),
            )
            .unwrap();
        assert!(npc.messages.iter().any(|m| m.contains("Spellbook")));
        let po = NpcOptions {
            players_option: true,
            abilities: None,
        };
        // Player's Option has its own paths now.
        let npc = rules
            .generate(&mut Rand::seeded(1), "Human", &fighter(2), &po)
            .unwrap();
        assert!(!npc.messages.iter().any(|m| m.contains("Player's Option")));
        // And it is saved as one, Core Rules NPCs as Core Rules ones.
        if rules.flavor == Flavor::Expansion {
            assert!(npc.character.skills_and_powers());
        }
        let core = rules
            .generate(
                &mut Rand::seeded(1),
                "Human",
                &fighter(2),
                &NpcOptions::default(),
            )
            .unwrap();
        assert!(!core.character.skills_and_powers());
    }

    #[test]
    fn unknown_names_are_errors_before_any_draw() {
        let rules = rules();
        let mut rand = Rand::seeded(1);
        let options = NpcOptions::default();
        assert!(
            rules
                .generate(&mut rand, "Human", &[("Bard".into(), 1)], &options)
                .is_err()
        );
        assert!(
            rules
                .generate(&mut rand, "Elf", &fighter(1), &options)
                .is_err()
        );
        assert!(rules.generate(&mut rand, "Human", &[], &options).is_err());
        assert_eq!(rand.calls(), 0);
    }

    #[test]
    fn groups_without_combinations_use_the_first_class() {
        let rules = rules();
        let options = GroupOptions {
            number: (2, 2),
            race: Some("Human".into()),
            ..GroupOptions::default()
        };
        let npcs = rules
            .generate_group(&mut Rand::seeded(3), &options)
            .unwrap();
        assert_eq!(npcs.len(), 2);
        for npc in &npcs {
            assert_eq!(npc.classes, fighter(1));
            assert_eq!(
                npc.messages[0],
                "Race/Class combination information unavailable for race: Human"
            );
        }
    }

    /// A template or the command line may name any level; the tables and
    /// the per-level loops stop at 100.
    #[test]
    fn levels_from_outside_the_forms_are_clamped() {
        let rules = rules();
        let mut rand = Rand::seeded(1);
        let options = NpcOptions::default();
        let g = rules
            .start(&mut rand, "Human", &fighter(100_000), &options)
            .unwrap();
        assert_eq!(g.levels, [100]);
        let g = rules
            .start(&mut rand, "Human", &fighter(-3), &options)
            .unwrap();
        assert_eq!(g.levels, [1]);
    }

    #[test]
    fn encounter_npcs_roll_their_number_after_the_character() {
        let rules = rules();
        let mut rand = Rand::seeded(9);
        let mut drawn = 0;
        let made = rules
            .encounter_npc(&mut rand, "Human", &fighter(2), |r| {
                drawn = r.calls();
                3
            })
            .unwrap();
        assert!(drawn > 2);
        assert_eq!(made.count, 3);
        assert_eq!(made.hit_points.len(), 3);
        assert!(made.hit_points.iter().all(|&h| h >= 2));
    }

    #[test]
    fn gnome_names_are_fixed() {
        let rules = rules();
        let mut rand = Rand::seeded(11);
        let mut g = Gen::new(
            &rules.data,
            &mut rand,
            &rules.session,
            "Gnome",
            &fighter(1),
            false,
        )
        .unwrap();
        let male = g.make_name("Gnome", true);
        let female = g.make_name("Gnome", false);
        assert!(["Norm", "David"].contains(&male.as_str()));
        assert!(["Norma", "Louise"].contains(&female.as_str()));
        assert_eq!(rand.calls(), 2);
    }

    #[test]
    fn items_merge_and_stay_sorted() {
        let mut list = Vec::new();
        inv_add(&mut list, It::new("Torch", 2), true);
        inv_add(&mut list, It::new("Backpack", 1), true);
        inv_add(&mut list, It::new("Torch", 3), true);
        let mut book = It::new("Spellbook", 1);
        book.bundle = Some(Vec::new());
        inv_add(&mut list, book.clone(), true);
        inv_add(&mut list, book, true);
        let names: Vec<(&str, i32)> = list.iter().map(|i| (i.name.as_str(), i.n)).collect();
        assert_eq!(
            names,
            [
                ("Backpack", 1),
                ("Spellbook", 1),
                ("Spellbook", 1),
                ("Torch", 5)
            ]
        );
    }

    #[test]
    fn kit_edits_last_for_the_session() {
        let s = Session::default();
        assert_eq!(s.kit_lists(3), None);
        s.set_kit_lists(3, (vec!["Animal".into()], Vec::new()));
        assert_eq!(s.kit_lists(3), Some((vec!["Animal".into()], Vec::new())));
    }
}
