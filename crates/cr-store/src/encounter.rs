//! The encounter generator of the DM Toolkit (Monsters and Encounters):
//! encounter templates (`Database/EncPlat.dat`, `UserDbas/EncPlatU.dat`),
//! the encounters made from them (`UserDbas/EncountU.dat`), the editing the
//! Encounter dialog does, the 2-20 frequency tables
//! (`UserDbas/EncTabU.dat`) and the texts the originals show and print.
//!
//! Generation reproduces the originals for a given seed: it draws from the
//! MSVC `rand()` ([`Rand`]) in the same order, quirks included, and rolls
//! the treasure with the treasure engine from the same stream. NPC lines
//! of a template run the NPC generator ([`crate::npc`]) from the same
//! stream too; only when it cannot make an NPC (its data failed to load,
//! or the line names an unknown race or class) does the line come back as
//! a [`PendingNpc`] instead of an NPC package. Addresses are the
//! Expansion's unless marked "2.0".
//!
//! ```no_run
//! # fn main() -> cr_store::Result<()> {
//! use cr_store::encounter::Rand;
//! let install = cr_store::Installation::open("/path/to/AD&D Core Rules 2.0")?;
//! let rules = install.encounter_rules()?;
//! let mut rand = Rand::seeded(628);
//! let generated = rules.generate("Orc, Wandering", &mut rand)?;
//! print!("{}", rules.encounter_text(&generated.encounter));
//! # Ok(())
//! # }
//! ```

mod generate;
mod group;
mod tables;
mod text;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

use cr_formats::Object;
use cr_formats::character::{CORE20_VERSION, Character};
use cr_formats::database::ObjectList;
use cr_formats::encounter as format;
use cr_formats::monster::Monster;
use cr_formats::parts::PartId;
use cr_formats::traps::Trap;

pub use crate::treasure::{Bundle, Flavor, Item, Prices, Rand};
pub use generate::{Generated, PendingNpc};
pub use group::group_job_title;
pub use tables::{
    CATEGORY_ROLLS, FREQUENCY_VERSION_20, FREQUENCY_VERSION_EXPANSION, FrequencyTable,
    FrequencyTables, LairMode, PICK_ROLLS, Source, TableFilter, frequency_version, roll_2_to_20,
    roll_and_pick,
};
pub use text::{dice_text, hit_dice_text, hit_point_text, npc_line, stat_line};

use cr_i18n::tr;

use crate::npc::NpcRules;
use crate::sheet::SheetRules;
use crate::treasure::TreasureRules;
use crate::{Error, Installation, Result};

/// `N d S * M + B`, as the template dialogs enter it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dice {
    pub count: i32,
    pub sides: i32,
    pub multiplier: i32,
    pub bonus: i32,
}

impl Dice {
    /// `count` dice of `sides` sides, times `multiplier`, plus `bonus`.
    pub fn new(count: i32, sides: i32, multiplier: i32, bonus: i32) -> Self {
        Self {
            count,
            sides,
            multiplier,
            bonus,
        }
    }

    fn of(values: &[i32]) -> Self {
        Self::new(values[0], values[1], values[2], values[3])
    }
}

/// What a dependent line counts: the monsters of a type when it has a
/// name, else the monsters of one name (§6.3).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reference {
    pub monster_type: String,
    pub monster: String,
}

impl Reference {
    /// The name the template printer writes.
    pub fn name(&self) -> &str {
        if self.monster_type.is_empty() {
            &self.monster
        } else {
            &self.monster_type
        }
    }
}

/// One monster line of a template (`CEncTemplateMonsterPropertiesOb`).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterLine {
    /// Percent chance; 100 rolls nothing.
    pub percent: i32,
    /// Runs in the second pass and counts the first pass's monsters.
    pub dependent: bool,
    /// "and": the second box appears too.
    pub and: bool,
    /// "or": a d100 over 50 takes the second box instead.
    pub or: bool,
    /// "for every [n]"; 0 adds once.
    pub per: i32,
    /// "beyond [n]".
    pub beyond: i32,
    pub reference: Reference,
    pub dice: Dice,
    pub monster: String,
    /// "randomly selected from the following list"; used from two
    /// entries on. Repeated entries weigh the draw.
    pub list: Vec<Monster>,
    pub second_dice: Dice,
    pub second_monster: String,
}

/// An NPC description of a template (`CEncounterNPCOb`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NpcDescription {
    pub name: String,
    pub race: String,
    /// Class and level, for the slots in use.
    pub classes: Vec<(String, i32)>,
}

impl NpcDescription {
    fn of(npc: &format::EncounterNpc) -> Self {
        Self {
            name: npc.name.clone(),
            race: npc.race.clone(),
            classes: npc
                .classes
                .iter()
                .zip(npc.levels)
                .filter(|(c, _)| !c.is_empty())
                .map(|(c, l)| (c.clone(), l))
                .collect(),
        }
    }
}

/// One NPC line of a template (`CEncTemplateNPCPropertiesOb`).
#[derive(Debug, Clone, PartialEq)]
pub struct NpcLine {
    pub percent: i32,
    pub dependent: bool,
    pub and: bool,
    pub or: bool,
    pub per: i32,
    pub beyond: i32,
    pub reference: Reference,
    pub dice: Dice,
    pub npc: NpcDescription,
    pub list: Vec<NpcDescription>,
    pub second_dice: Dice,
    pub second_npc: NpcDescription,
}

/// Monsters that come with an item (`CEncTemplateNumAppearOb`).
#[derive(Debug, Clone, PartialEq)]
pub struct Escort {
    pub dice: Dice,
    pub monster: Monster,
}

/// The coin an item line holds (+0xdc0).
pub fn coin_name(coin: i32) -> &'static str {
    match coin {
        0 => "* Platinum Pieces",
        1 => "* Gold Pieces",
        3 => "* Copper Pieces",
        _ => "* Silver Pieces",
    }
}

/// One item line of a template (`CEncTemplateItemPropertiesOb`).
#[derive(Debug, Clone, PartialEq)]
pub struct ItemLine {
    pub percent: i32,
    /// Shown as "Dependent" in the dialog; generation only looks at the
    /// reference.
    pub dependent: bool,
    pub per: i32,
    pub beyond: i32,
    /// No names: the item is not dependent.
    pub reference: Reference,
    /// The item's name (the part's).
    pub item: String,
    pub quantity: Dice,
    /// 0 platinum, 1 gold, 2 silver, 3 copper ([`coin_name`]).
    pub coin: i32,
    /// "containing" so many coins per item.
    pub coins: Dice,
    /// "These Monsters will appear if the previous Item(s) appear".
    pub escorts: Vec<Escort>,
    /// "For each Item".
    pub per_item: Vec<Escort>,
    /// "Double the number of these Monsters".
    pub doubled: Vec<String>,
    /// Groups of items (+0xe10), kept between generations as the original
    /// keeps it in the template.
    groups: Kept,
}

/// A number a template keeps between generations, which a generation
/// changes through the rules it shares.
#[derive(Debug, Default)]
struct Kept(AtomicI32);

impl Kept {
    fn get(&self) -> i32 {
        self.0.load(Ordering::Relaxed)
    }

    fn set(&self, value: i32) {
        self.0.store(value, Ordering::Relaxed)
    }
}

impl Clone for Kept {
    fn clone(&self) -> Self {
        Self(AtomicI32::new(self.get()))
    }
}

impl PartialEq for Kept {
    fn eq(&self, other: &Self) -> bool {
        self.get() == other.get()
    }
}

/// An encounter template (`CEncTemplateOb`).
#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    pub name: String,
    /// From `UserDbas/EncPlatU.dat`.
    pub user: bool,
    pub monster_type: String,
    pub description: String,
    /// Climate/terrain category ("Any Land").
    pub climate_terrain: String,
    /// Frequency in percent; 0 is exempt from the 2-20 tables.
    pub frequency: i32,
    /// "Number Of Hit Dice" of the 2-20 tables.
    pub hit_dice: i32,
    /// Both lair and wandering, lair only, wandering only.
    pub placement: [bool; 3],
    pub climates: [i32; 150],
    /// Lair treasure, A to Z.
    pub lair_treasure: [i32; 26],
    pub monsters: Vec<MonsterLine>,
    pub npcs: Vec<NpcLine>,
    pub traps: Vec<Trap>,
    pub items: Vec<ItemLine>,
}

/// Monsters of one kind in an encounter (`CEncounterMonsterPackageOb`).
#[derive(Debug, Clone, PartialEq)]
pub struct MonsterPackage {
    pub count: i32,
    pub monster: Monster,
    /// (hit points, how many), in the order the values first came up.
    /// "Double these monsters" leaves it as it was, so it may add up to
    /// less than `count`.
    pub hit_points: Vec<(i32, i32)>,
    /// (hit points, how many) set with the "Monsters" spinner since the
    /// encounter was opened, which Re-roll keeps. The file has no room
    /// for it.
    pub hand_set: Vec<(i32, i32)>,
}

/// NPCs in an encounter (`CEncounterNPCPackageOb`): one character shared
/// by every individual.
#[derive(Debug, Clone, PartialEq)]
pub struct NpcPackage {
    pub count: i32,
    pub character: Character,
    /// One entry per individual, hit points in `part_type`.
    pub hit_points: Vec<PartId>,
}

impl MonsterPackage {
    /// The values the Hit Points spinner of "Monsters for the Encounter"
    /// (IDD 292) walks over (0x64f8c9): every result of the hit dice, from
    /// `dice + bonus` to `dice × sides + bonus`.
    pub fn hit_point_range(&self) -> (i32, i32) {
        let m = &self.monster;
        let (dice, bonus, sides) = (m.hit_dice, m.unknown_0x438, m.hit_die_size);
        (
            dice.wrapping_add(bonus),
            dice.wrapping_mul(sides).wrapping_add(bonus),
        )
    }

    /// How many monsters have `hit_points`.
    pub fn count_with(&self, hit_points: i32) -> i32 {
        self.hit_points
            .iter()
            .find(|(hp, _)| *hp == hit_points)
            .map_or(0, |(_, n)| *n)
    }

    /// "Unassigned Monsters": those no hit point value counts.
    pub fn unassigned(&self) -> i32 {
        self.count
            .wrapping_sub(self.hit_points.iter().map(|(_, n)| *n).sum::<i32>())
    }

    /// The most monsters the "Monsters" spinner may give `hit_points`: those
    /// that have them and the unassigned ones (0x64f8c9).
    pub fn most_with(&self, hit_points: i32) -> i32 {
        self.count_with(hit_points)
            .wrapping_add(self.unassigned().max(0))
    }

    /// The "Monsters" spinner (0x64fa96): `count` monsters have
    /// `hit_points`. None removes the value; a new one goes at the end.
    pub fn set_count_with(&mut self, hit_points: i32, count: i32) {
        let count = count.clamp(0, self.most_with(hit_points));
        match self.hand_set.iter().position(|(hp, _)| *hp == hit_points) {
            Some(i) if count == 0 => {
                self.hand_set.remove(i);
            }
            Some(i) => self.hand_set[i].1 = count,
            None if count > 0 => self.hand_set.push((hit_points, count)),
            None => {}
        }
        let at = self.hit_points.iter().position(|(hp, _)| *hp == hit_points);
        match (at, count) {
            (Some(i), 0) => {
                self.hit_points.remove(i);
            }
            (Some(i), n) => self.hit_points[i].1 = n,
            (None, 0) => {}
            (None, n) => self.hit_points.push((hit_points, n)),
        }
    }
}

impl NpcPackage {
    /// The Add NPC… button (0x63e814): a saved character, once, with no
    /// hit points rolled.
    pub fn of_character(character: Character) -> Self {
        Self {
            count: 1,
            character,
            hit_points: Vec::new(),
        }
    }

    /// The hit points of each individual.
    pub fn individual_hit_points(&self) -> Vec<i32> {
        self.hit_points.iter().map(|p| p.part_type).collect()
    }
}

/// A package of an encounter, as the dialog's list holds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Package {
    Monster(usize),
    Npc(usize),
}

/// An encounter (`CEncounterOb`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Encounter {
    pub name: String,
    /// Always 0.
    pub unknown_0x7c: i32,
    pub monster_type: String,
    /// The template it was made from.
    pub template: String,
    pub description: String,
    pub monsters: Vec<MonsterPackage>,
    pub npcs: Vec<NpcPackage>,
    pub traps: Vec<Trap>,
    pub treasure: Bundle,
    pub items: Bundle,
    /// The template's lair treasure, A to Z.
    pub lair_treasure: [i32; 26],
}

/// Encounter Totals of the dialog (0x647983).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Totals {
    /// Treasure, items and what the monsters and NPCs carry, in gold
    /// pieces (each bundle's copper value floored separately).
    pub gold_value: i32,
    /// The monsters' experience times their number, plus each NPC
    /// package's experience value ([`EncounterRules::npc_experience`])
    /// times its number.
    pub monster_xp: i32,
    /// Experience of the magic items in the same bundles.
    pub treasure_xp: i32,
}

/// Why the Traps dialog (IDD 295) refused to add or remove a trap, with
/// the original's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TrapError {
    #[error("Only one copy of any trap my be added to an encounter")]
    AlreadyIn,
    #[error("Unable to add Trap.  The Trap was not found.")]
    NotFound,
    #[error("Unable to remove Trap.")]
    NotIn,
}

/// "Add Trap to this encounter" (0x53bb2e): a copy of the trap named
/// `name` (exactly), the user's first, at the end of `traps`, an
/// encounter's or a template's. A name already there (exactly) is refused.
pub fn add_trap(
    traps: &mut Vec<Trap>,
    db: &crate::userdb::UserDb<crate::userdb::traps::Traps>,
    name: &str,
) -> std::result::Result<(), TrapError> {
    if traps.iter().any(|t| t.name == name) {
        return Err(TrapError::AlreadyIn);
    }
    let trap = db
        .find(0, name)
        .and_then(|(origin, i)| db.get(origin, i))
        .ok_or(TrapError::NotFound)?;
    traps.push(trap.clone());
    Ok(())
}

/// "Remove Trap from this encounter" (0x53bded): the first trap named
/// `name` (exactly).
pub fn remove_trap(traps: &mut Vec<Trap>, name: &str) -> std::result::Result<(), TrapError> {
    let i = traps
        .iter()
        .position(|t| t.name == name)
        .ok_or(TrapError::NotIn)?;
    traps.remove(i);
    Ok(())
}

/// Why an encounter could not be saved, with the original's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    #[error("{}", tr("A name must be supplied."))]
    NoName,
    #[error("{}", tr("Name already used."))]
    NameUsed,
}

fn wrong_object(what: &str, object: &Object) -> Error {
    Error::Invalid(format!("{what}: unexpected {}", object.class().0))
}

impl MonsterLine {
    fn of(p: &format::TemplateMonsterProperties) -> Result<Self> {
        Ok(Self {
            percent: p.percent,
            dependent: p.flags[0] != 0,
            and: p.flags[1] != 0,
            or: p.flags[2] != 0,
            per: p.per,
            beyond: p.beyond,
            reference: Reference {
                monster_type: p.monster_type.name.clone(),
                monster: p.reference_name.clone(),
            },
            dice: Dice::of(&p.dice[..4]),
            monster: p.monster_name.clone(),
            list: monsters_of(&p.monsters, "template monster list")?,
            second_dice: Dice::of(&p.dice[4..]),
            second_monster: p.second_name.clone(),
        })
    }
}

fn monsters_of(objects: &[Object], what: &str) -> Result<Vec<Monster>> {
    objects
        .iter()
        .map(|o| match o {
            Object::Monster(m) => Ok((**m).clone()),
            other => Err(wrong_object(what, other)),
        })
        .collect()
}

fn escorts_of(objects: &[Object]) -> Result<Vec<Escort>> {
    objects
        .iter()
        .map(|o| match o {
            Object::TemplateNumAppear(n) => Ok(Escort {
                dice: Dice::of(&n.dice),
                monster: (*n.monster).clone(),
            }),
            other => Err(wrong_object("item monsters", other)),
        })
        .collect()
}

impl Template {
    fn of(t: &format::EncounterTemplate, user: bool) -> Result<Self> {
        let mut monsters = Vec::new();
        for o in &t.monsters {
            match o {
                Object::TemplateMonsterProperties(p) => monsters.push(MonsterLine::of(p)?),
                other => return Err(wrong_object(&t.name, other)),
            }
        }
        let mut npcs = Vec::new();
        for o in &t.npcs {
            let Object::TemplateNpcProperties(p) = o else {
                return Err(wrong_object(&t.name, o));
            };
            let list = p
                .npcs
                .iter()
                .map(|o| match o {
                    Object::EncounterNpc(n) => Ok(NpcDescription::of(n)),
                    other => Err(wrong_object(&t.name, other)),
                })
                .collect::<Result<_>>()?;
            npcs.push(NpcLine {
                percent: p.percent,
                dependent: p.flags[0] != 0,
                and: p.flags[1] != 0,
                or: p.flags[2] != 0,
                per: p.per,
                beyond: p.beyond,
                reference: Reference {
                    monster_type: p.monster_type.name.clone(),
                    monster: p.reference_name.clone(),
                },
                dice: Dice::of(&p.dice[..4]),
                npc: NpcDescription::of(&p.npc),
                list,
                second_dice: Dice::of(&p.dice[4..]),
                second_npc: NpcDescription::of(&p.second_npc),
            });
        }
        let mut items = Vec::new();
        for o in &t.items {
            let Object::TemplateItemProperties(p) = o else {
                return Err(wrong_object(&t.name, o));
            };
            items.push(ItemLine {
                percent: p.percent,
                dependent: p.dependency[0] != 0,
                per: p.dependency[1],
                beyond: p.dependency[2],
                reference: Reference {
                    monster_type: p.monster_type.name.clone(),
                    monster: p.monster.name.clone(),
                },
                item: p.part.head.name.clone(),
                quantity: Dice::of(&p.dice[..4]),
                coin: p.dice[4],
                coins: Dice::of(&p.dice[5..]),
                escorts: escorts_of(&p.escorts)?,
                per_item: escorts_of(&p.per_item)?,
                doubled: p.monster_names.clone(),
                groups: Kept::default(),
            });
        }
        let traps = t
            .traps
            .iter()
            .map(|o| match o {
                Object::Trap(trap) => Ok((**trap).clone()),
                other => Err(wrong_object(&t.name, other)),
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            name: t.name.clone(),
            user,
            monster_type: t.monster_type.clone(),
            description: t.notes.clone(),
            climate_terrain: t.climate_terrain.clone(),
            frequency: t.frequency,
            hit_dice: t.hit_dice,
            placement: t.placement.map(|f| f != 0),
            climates: t.climates,
            lair_treasure: t.lair_treasure,
            monsters,
            npcs,
            traps,
            items,
        })
    }
}

/// The monster databases: `Database/Monster.dat`, then
/// `UserDbas/MonsterU.dat`.
#[derive(Debug, Clone, Default)]
struct Monsters {
    list: Vec<Monster>,
    /// First monster of each name in the standard and the user database.
    by_name: [HashMap<String, usize>; 2],
}

impl Monsters {
    fn push(&mut self, monster: Monster, user: bool) {
        self.by_name[usize::from(user)]
            .entry(monster.name.clone())
            .or_insert(self.list.len());
        self.list.push(monster);
    }

    fn in_db(&self, name: &str, user: bool) -> Option<&Monster> {
        self.by_name[usize::from(user)]
            .get(name)
            .map(|&i| &self.list[i])
    }

    /// The template lines' lookup (0x46e395) and the Add dialog's
    /// (0x64f007): the standard database first.
    fn standard_first(&self, name: &str) -> Option<&Monster> {
        self.in_db(name, false).or_else(|| self.in_db(name, true))
    }

    /// The validation of a template (0x644d29): the user database first.
    fn user_first(&self, name: &str) -> Option<&Monster> {
        self.in_db(name, true).or_else(|| self.in_db(name, false))
    }

    /// Re-copies a template's monster from the database by name; a name
    /// not found keeps the copy stored in the template.
    fn refresh(&self, monster: &mut Monster) {
        if monster.name.is_empty() {
            return;
        }
        if let Some(m) = self.user_first(&monster.name) {
            *monster = m.clone();
        }
    }
}

/// What the encounter screens read: templates, monsters and the treasure
/// engine, loaded once per installation.
#[derive(Debug, Clone)]
pub struct EncounterRules {
    flavor: Flavor,
    templates: Vec<Template>,
    /// First template of each name, standard ones first (0x641c98).
    by_name: HashMap<String, usize>,
    monsters: Monsters,
    treasure: TreasureRules,
    /// Levels, armor class and the rest an NPC's experience value and
    /// title need.
    sheet: Arc<SheetRules>,
    /// The NPC generator for the template's NPC lines, or why it could
    /// not be loaded.
    npc: std::result::Result<Arc<NpcRules>, String>,
}

const TEMPLATES: [&str; 2] = ["Database/EncPlat.dat", "UserDbas/EncPlatU.dat"];
const MONSTERS: [&str; 2] = ["Database/Monster.dat", "UserDbas/MonsterU.dat"];
const SAVED: &str = "UserDbas/EncountU.dat";
const STANDARD: &str = "Database/Encount.dat";

impl Installation {
    fn object_list(&self, relative: &str) -> Result<Option<ObjectList>> {
        if self.path(relative).is_none() {
            return Ok(None);
        }
        ObjectList::parse(&self.read(relative)?)
            .map(Some)
            .map_err(|source| Error::Format {
                path: relative.into(),
                source,
            })
    }

    /// Loads the encounter templates, the monsters and the treasure tables.
    /// Every template's monster copies are refreshed from the monster
    /// databases as the original does before each generation (0x6449dc).
    pub fn encounter_rules(&self) -> Result<EncounterRules> {
        let treasure = self.treasure_rules()?;
        let mut monsters = Monsters::default();
        for (user, relative) in MONSTERS.into_iter().enumerate() {
            for o in self
                .object_list(relative)?
                .map_or(Vec::new(), |l| l.objects)
            {
                match o {
                    Object::Monster(m) => monsters.push(*m, user == 1),
                    other => return Err(wrong_object(relative, &other)),
                }
            }
        }
        let mut templates = Vec::new();
        for (user, relative) in TEMPLATES.into_iter().enumerate() {
            for o in self
                .object_list(relative)?
                .map_or(Vec::new(), |l| l.objects)
            {
                match &o {
                    Object::EncounterTemplate(t) => templates.push(Template::of(t, user == 1)?),
                    other => return Err(wrong_object(relative, other)),
                }
            }
        }
        for t in &mut templates {
            for line in &mut t.monsters {
                line.list.iter_mut().for_each(|m| monsters.refresh(m));
            }
            for item in &mut t.items {
                for e in item.escorts.iter_mut().chain(&mut item.per_item) {
                    monsters.refresh(&mut e.monster);
                }
            }
        }
        let mut by_name = HashMap::new();
        for (i, t) in templates.iter().enumerate() {
            by_name.entry(t.name.clone()).or_insert(i);
        }
        Ok(EncounterRules {
            flavor: treasure.flavor(),
            templates,
            by_name,
            monsters,
            treasure,
            sheet: Arc::new(self.sheet_rules()?),
            npc: self.npc_rules().map(Arc::new).map_err(|e| e.to_string()),
        })
    }

    /// The user's encounters (`UserDbas/EncountU.dat`), in file order.
    pub fn saved_encounters(&self) -> Result<Vec<Encounter>> {
        self.encounters_in(SAVED)
    }

    /// The standard encounters (`Database/Encount.dat`, shipped empty).
    pub fn standard_encounters(&self) -> Result<Vec<Encounter>> {
        self.encounters_in(STANDARD)
    }

    fn encounters_in(&self, relative: &str) -> Result<Vec<Encounter>> {
        if self.path(relative).is_none() {
            return Ok(Vec::new());
        }
        parse_encounters(&self.read(relative)?)
            .map_err(|e| Error::Invalid(format!("{relative}: {e}")))
    }

    /// Replaces `UserDbas/EncountU.dat` with `list`, as the original does
    /// when the Encounters screen closes; the old file is kept as
    /// `EncountU.dat.bak`. Core Rules 2.0 cannot read Expansion NPCs, so
    /// for it any NPC character that is not `TSRP2 V29` is refused.
    pub fn write_saved_encounters(&self, list: &[Encounter]) -> Result<()> {
        let flavor = flavor_of(self);
        check_flavor(list, flavor)?;
        let bytes = encounters_to_bytes(list)?;
        replace_or_create(self, SAVED, "EncountU.dat", &bytes)
    }
}

/// The program an installation belongs to, as the treasure engine decides
/// it: the Expansion has `UserDbas/AllowedU.dat`.
pub fn flavor_of(install: &Installation) -> Flavor {
    if install.path("UserDbas/AllowedU.dat").is_some() {
        Flavor::Expansion
    } else {
        Flavor::Core20
    }
}

fn check_flavor(list: &[Encounter], flavor: Flavor) -> Result<()> {
    if flavor == Flavor::Expansion {
        return Ok(());
    }
    for e in list {
        for npc in &e.npcs {
            if npc.character.version != CORE20_VERSION {
                return Err(Error::Invalid(tr!(
                    "{encounter}: the NPC {name} is a {version} character, which Core Rules 2.0 cannot read",
                    encounter = e.name,
                    name = npc.character.data.name,
                    version = npc.character.version
                )));
            }
        }
    }
    Ok(())
}

/// Writes `bytes` to `relative`, replacing the file in place when it
/// exists and otherwise creating it as `file` in `UserDbas`; an error when
/// that folder is missing.
pub(crate) fn replace_or_create(
    install: &Installation,
    relative: &str,
    file: &str,
    bytes: &[u8],
) -> Result<()> {
    if let Some(path) = install.path(relative) {
        return crate::edit::replace(&path, bytes);
    }
    let folder = install
        .path("UserDbas")
        .ok_or_else(|| Error::Invalid(tr("the installation has no UserDbas folder").into()))?;
    crate::edit::write_file(&folder.join(file), bytes)
}

/// Reads an `EncountU.dat` (a `CObList` of `CEncounterOb`).
pub fn parse_encounters(data: &[u8]) -> std::result::Result<Vec<Encounter>, String> {
    let list = ObjectList::parse(data).map_err(|e| e.to_string())?;
    list.objects
        .iter()
        .map(|o| match o {
            Object::Encounter(e) => Encounter::from_record(e).map_err(|e| e.to_string()),
            other => Err(format!("not an encounter: {}", other.class().0)),
        })
        .collect()
}

/// The bytes of an `EncountU.dat` holding `list`, as the original writes
/// it.
pub fn encounters_to_bytes(list: &[Encounter]) -> Result<Vec<u8>> {
    ObjectList {
        objects: list
            .iter()
            .map(|e| Object::Encounter(Box::new(e.to_record())))
            .collect(),
    }
    .to_bytes()
    .map_err(|source| Error::Format {
        path: SAVED.into(),
        source,
    })
}

/// Checks a name as the dialog's OK does (0x647542 on both databases):
/// trimmed and without regard to case, it must be new among `list`
/// (`except` is the encounter being edited).
pub fn check_name(
    list: &[Encounter],
    name: &str,
    except: Option<usize>,
) -> std::result::Result<(), NameError> {
    let key = |n: &str| n.trim().to_ascii_uppercase();
    let wanted = key(name);
    if wanted.is_empty() {
        return Err(NameError::NoName);
    }
    let used = list
        .iter()
        .enumerate()
        .any(|(i, e)| Some(i) != except && key(&e.name) == wanted);
    if used {
        Err(NameError::NameUsed)
    } else {
        Ok(())
    }
}

/// OK in the Encounter dialog (0x46ef0e): checks the name, then replaces
/// the encounter at `except` or adds it at the end.
pub fn store_encounter(
    list: &mut Vec<Encounter>,
    encounter: Encounter,
    except: Option<usize>,
) -> std::result::Result<(), NameError> {
    check_name(list, &encounter.name, except)?;
    match except {
        Some(i) if i < list.len() => list[i] = encounter,
        _ => list.push(encounter),
    }
    Ok(())
}

impl Encounter {
    /// The encounter a file record holds; an object of the wrong class is
    /// an error.
    pub fn from_record(r: &format::Encounter) -> Result<Self> {
        let monsters = r
            .monsters
            .iter()
            .map(|o| match o {
                Object::MonsterPackage(p) => Ok(MonsterPackage {
                    count: p.count,
                    monster: (*p.monster).clone(),
                    hit_points: p
                        .hit_points
                        .iter()
                        .map(|o| match o {
                            Object::MonsterHp(h) => Ok((h.hit_points, h.count)),
                            other => Err(wrong_object(&r.name, other)),
                        })
                        .collect::<Result<_>>()?,
                    hand_set: Vec::new(),
                }),
                other => Err(wrong_object(&r.name, other)),
            })
            .collect::<Result<_>>()?;
        let npcs = r
            .npcs
            .iter()
            .map(|o| match o {
                Object::NpcPackage(p) => Ok(NpcPackage {
                    count: p.count,
                    character: (*p.character).clone(),
                    hit_points: p
                        .hit_points
                        .iter()
                        .map(|o| match o {
                            Object::PartId(id) => Ok(id.clone()),
                            other => Err(wrong_object(&r.name, other)),
                        })
                        .collect::<Result<_>>()?,
                }),
                other => Err(wrong_object(&r.name, other)),
            })
            .collect::<Result<_>>()?;
        let traps = r
            .traps
            .iter()
            .map(|o| match o {
                Object::Trap(t) => Ok((**t).clone()),
                other => Err(wrong_object(&r.name, other)),
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            name: r.name.clone(),
            unknown_0x7c: r.unknown_0x7c,
            monster_type: r.monster_type.clone(),
            template: r.template.clone(),
            description: r.description.clone(),
            monsters,
            npcs,
            traps,
            treasure: Bundle::from_inventory(&r.treasure)?,
            items: Bundle::from_inventory(&r.items)?,
            lair_treasure: r.lair_treasure,
        })
    }

    /// The file record of the encounter.
    pub fn to_record(&self) -> format::Encounter {
        format::Encounter {
            name: self.name.clone(),
            unknown_0x7c: self.unknown_0x7c,
            monster_type: self.monster_type.clone(),
            template: self.template.clone(),
            description: self.description.clone(),
            monsters: self
                .monsters
                .iter()
                .map(|p| {
                    Object::MonsterPackage(Box::new(format::MonsterPackage {
                        count: p.count,
                        monster: Box::new(p.monster.clone()),
                        hit_points: p
                            .hit_points
                            .iter()
                            .map(|&(hit_points, count)| {
                                Object::MonsterHp(format::MonsterHp { hit_points, count })
                            })
                            .collect(),
                    }))
                })
                .collect(),
            npcs: self
                .npcs
                .iter()
                .map(|p| {
                    Object::NpcPackage(Box::new(format::NpcPackage {
                        count: p.count,
                        character: Box::new(p.character.clone()),
                        hit_points: p.hit_points.iter().cloned().map(Object::PartId).collect(),
                    }))
                })
                .collect(),
            traps: self
                .traps
                .iter()
                .map(|t| Object::Trap(Box::new(t.clone())))
                .collect(),
            treasure: self.treasure.to_inventory(),
            items: self.items.to_inventory(),
            lair_treasure: self.lair_treasure,
        }
    }

    /// The packages in the dialog's order: monsters, then NPCs.
    pub fn packages(&self) -> Vec<Package> {
        (0..self.monsters.len())
            .map(Package::Monster)
            .chain((0..self.npcs.len()).map(Package::Npc))
            .collect()
    }

    /// A package as the dialog's list writes it (0x63d415 → 0x63d876, 2.0
    /// 0x4b7520): "9 - Orc", "1 - Borin Pedraforte Dwarf F1", "13 - Human
    /// T1" (see [`EncounterRules::npc_name`]).
    pub fn package_line(&self, package: Package, rules: &EncounterRules) -> Option<String> {
        Some(match package {
            Package::Monster(i) => {
                let p = self.monsters.get(i)?;
                format!("{} - {}", p.count, p.monster.name)
            }
            Package::Npc(i) => {
                let p = self.npcs.get(i)?;
                format!("{} - {}", p.count, rules.npc_name(p))
            }
        })
    }

    /// Edit… (0x63dba3): a new number for a package, 1 to 100,000,000. A
    /// monster package rolls its hit points again, as many as
    /// [`roll_hit_points`](EncounterRules::roll_hit_points) does; an NPC
    /// package only takes the number. The same number, or 0, changes nothing.
    pub fn set_count(
        &mut self,
        package: Package,
        count: i32,
        rules: &EncounterRules,
        rand: &mut Rand,
    ) {
        let count = count.clamp(0, 100_000_000);
        match package {
            Package::Monster(i) => {
                if let Some(p) = self.monsters.get_mut(i)
                    && count != 0
                    && count != p.count
                {
                    p.count = count;
                    rules.roll_hit_points(p, rand);
                }
            }
            Package::Npc(i) => {
                if let Some(p) = self.npcs.get_mut(i)
                    && count != 0
                {
                    p.count = count;
                }
            }
        }
    }

    /// Delete (0x63e29a).
    pub fn remove(&mut self, package: Package) {
        match package {
            Package::Monster(i) if i < self.monsters.len() => {
                self.monsters.remove(i);
            }
            Package::Npc(i) if i < self.npcs.len() => {
                self.npcs.remove(i);
            }
            _ => {}
        }
    }

    /// Add NPC… (0x63e814): `character` once. Core Rules 2.0 can only hold
    /// its own characters (`TSRP2 V29`).
    pub fn add_npc(&mut self, character: Character, flavor: Flavor) -> Result<()> {
        if flavor == Flavor::Core20 && character.version != CORE20_VERSION {
            return Err(Error::Invalid(tr!(
                "{name} is a {version} character; Core Rules 2.0 reads only {core20}",
                name = character.data.name,
                version = character.version,
                core20 = CORE20_VERSION
            )));
        }
        self.npcs.push(NpcPackage::of_character(character));
        Ok(())
    }

    /// The prices the encounter dialog totals with: opening the encounter
    /// copies its NPCs (0x41adb5), so the last NPC package decides (see
    /// [`Prices`]); with no NPC, the Player's Handbook ones, which is what
    /// the program has after any character was made or read without Skills
    /// & Powers.
    pub fn prices(&self) -> Prices {
        self.npcs
            .last()
            .map_or(Prices::Handbook, |p| Prices::after(&p.character))
    }

    /// The treasure types the Treasure… button opens the roller with
    /// (0x63de14): the lair treasure plus each monster's letters times its
    /// number.
    pub fn treasure_counts(&self) -> [i32; 26] {
        let mut counts = self.lair_treasure;
        for p in &self.monsters {
            for (c, (_, letters)) in counts.iter_mut().zip(p.monster.unknown_0x25c) {
                *c = c.wrapping_add(letters.wrapping_mul(p.count));
            }
        }
        counts
    }
}

/// The most work one Generate does for a template, or one roll of a
/// package's hit points, in dice: the counts come from a template or a
/// monster record, which may be anyone's (lesson L-001, D-059). It is the
/// highest number of monsters the original lets one type; its own
/// templates need far less. What costs more than a die counts as many:
/// [`CHARACTER_WORK`], [`NPC_WORK`], [`VALUE_WORK`] and a die for each
/// byte of a monster's record copied into the encounter.
pub const MOST_ROLLS: u32 = 100_000_000;

/// The dice a character the NPC generator makes counts as (2 or 3 ms).
const CHARACTER_WORK: u32 = 100_000;

/// The dice an NPC counts as: it has hit points of its own, rolled for
/// every level and kept in the file.
const NPC_WORK: u32 = 1_000;

/// The dice a new hit point value of a package counts as, past the first
/// thousand: each is kept, and written as an object in the file.
const VALUE_WORK: u32 = 100;

/// The work still allowed, out of [`MOST_ROLLS`].
#[derive(Debug, Clone, Copy)]
struct Budget {
    left: u32,
    /// Whether more were asked for than were left.
    refused: bool,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            left: MOST_ROLLS,
            refused: false,
        }
    }
}

impl Budget {
    /// Takes `dice` of what is left. When there are not so many it takes
    /// all, so that nothing is rolled after the first refusal.
    fn spend(&mut self, dice: u32) -> bool {
        let left = self.left.checked_sub(dice);
        self.left = left.unwrap_or(0);
        self.refused |= left.is_none();
        left.is_some()
    }

    /// Takes the work of one character and of the individuals a line makes
    /// of it: `rolled`, at least 1 and no more than there is work left for.
    fn npcs(&mut self, rolled: i32) -> i32 {
        let most = self.left.saturating_sub(CHARACTER_WORK) / NPC_WORK;
        let n = rolled.clamp(1, most.max(1) as i32);
        self.refused |= rolled > n;
        self.spend(CHARACTER_WORK + n as u32 * NPC_WORK);
        n
    }
}

impl EncounterRules {
    /// The program whose rules apply.
    pub fn flavor(&self) -> Flavor {
        self.flavor
    }

    /// Follows another program's rules (for comparing the two).
    pub fn set_flavor(&mut self, flavor: Flavor) {
        self.flavor = flavor;
        self.treasure.set_flavor(flavor);
    }

    /// The treasure engine the encounters roll with.
    pub fn treasure_rules(&self) -> &TreasureRules {
        &self.treasure
    }

    /// Every template, standard ones first, in file order.
    pub fn templates(&self) -> &[Template] {
        &self.templates
    }

    /// The template of that name, the standard one first (0x641c98).
    pub fn template(&self, name: &str) -> Option<&Template> {
        self.by_name.get(name).map(|&i| &self.templates[i])
    }

    /// The templates the template-select dialog lists for a monster type
    /// ("~All" lists every one).
    pub fn templates_of_type<'a>(
        &'a self,
        monster_type: &'a str,
    ) -> impl Iterator<Item = &'a Template> {
        self.templates
            .iter()
            .filter(move |t| monster_type == "~All" || t.monster_type == monster_type)
    }

    /// Every monster, `Monster.dat` then `MonsterU.dat`.
    pub fn monsters(&self) -> &[Monster] {
        &self.monsters.list
    }

    /// A monster by name as the Add dialog finds it: the standard database
    /// first.
    pub fn monster(&self, name: &str) -> Option<&Monster> {
        self.monsters.standard_first(name)
    }

    /// `rand_between(lo, hi)` (0x554d44): `rand() % (hi - lo + 1) + lo`.
    /// With an empty range the Expansion returns 0 without drawing; 2.0
    /// inlines it without the check (a range of 0 would divide by zero
    /// there and gives 0 here too).
    pub fn between(&self, rand: &mut Rand, lo: i32, hi: i32) -> i32 {
        let n = hi.wrapping_add(1).wrapping_sub(lo);
        if n == 0 || (n < 0 && self.flavor == Flavor::Expansion) {
            return 0;
        }
        (rand.rand() % n).wrapping_add(lo)
    }

    /// `(Σ count dice of sides) × multiplier + bonus` (0x6521a9).
    pub fn roll(&self, rand: &mut Rand, dice: Dice) -> i32 {
        self.roll_within(rand, dice, &mut Budget::default())
    }

    /// [`roll`](Self::roll) with the dice `budget` still allows.
    fn roll_within(&self, rand: &mut Rand, dice: Dice, budget: &mut Budget) -> i32 {
        let mut sum = 0i32;
        for _ in 0..dice.count {
            if !budget.spend(1) {
                break;
            }
            sum = sum.wrapping_add(self.between(rand, 1, dice.sides));
        }
        sum.wrapping_mul(dice.multiplier).wrapping_add(dice.bonus)
    }

    /// A number in the monster's own No. Appearing range.
    fn number_appearing(&self, rand: &mut Rand, monster: &Monster) -> i32 {
        self.between(
            rand,
            monster.number_appearing_min,
            monster.number_appearing_max,
        )
    }

    /// Rolls the hit points of every monster of a package (0x6406f4):
    /// `Σ hit dice + bonus` each, equal values merged. Those set by hand
    /// ([`MonsterPackage::hand_set`]) are kept, which the original's
    /// later patch does too; the rest are rolled. Those past
    /// [`MOST_ROLLS`] dice stay [unassigned](MonsterPackage::unassigned).
    pub fn roll_hit_points(&self, package: &mut MonsterPackage, rand: &mut Rand) {
        self.roll_hit_points_within(package, rand, &mut Budget::default());
    }

    /// [`roll_hit_points`](Self::roll_hit_points) with the dice `budget`
    /// still allows.
    fn roll_hit_points_within(
        &self,
        package: &mut MonsterPackage,
        rand: &mut Rand,
        budget: &mut Budget,
    ) {
        let m = &package.monster;
        let (dice, bonus, sides) = (m.hit_dice, m.unknown_0x438, m.hit_die_size);
        package.hit_points.clear();
        let mut left = package.count.max(0);
        package.hand_set.retain_mut(|(_, n)| {
            *n = (*n).min(left);
            left -= *n;
            *n > 0
        });
        package.hit_points.clone_from(&package.hand_set);
        // Where each value is in the list, which keeps the order they came.
        let mut at: HashMap<i32, usize> = HashMap::new();
        for (i, (hp, _)) in package.hit_points.iter().enumerate() {
            at.entry(*hp).or_insert(i);
        }
        for _ in 0..left {
            if !budget.spend(dice.max(1) as u32) {
                break;
            }
            let mut hp = 0i32;
            for _ in 0..dice {
                hp = hp.wrapping_add(self.between(rand, 1, sides));
            }
            hp = hp.wrapping_add(bonus);
            match at.get(&hp) {
                Some(&i) => {
                    let n = &mut package.hit_points[i].1;
                    *n = n.wrapping_add(1);
                }
                None => {
                    if at.len() >= 1_000 {
                        budget.spend(VALUE_WORK);
                    }
                    at.insert(hp, package.hit_points.len());
                    package.hit_points.push((hp, 1));
                }
            }
        }
    }

    /// A package as the Add… dialog makes it (0x64f007): the monster from
    /// the database, `count` kept only within its No. Appearing range
    /// (else its low end), hit points rolled. A monster with no No.
    /// Appearing, as a new one is made, comes one: a count of none is not
    /// one the encounter can show or change.
    pub fn new_monster_package(
        &self,
        name: &str,
        count: Option<i32>,
        rand: &mut Rand,
    ) -> Option<MonsterPackage> {
        let monster = self.monster(name)?.clone();
        let (min, max) = (monster.number_appearing_min, monster.number_appearing_max);
        let count = match count {
            Some(n) if (min..=max).contains(&n) => n,
            _ => min,
        }
        .max(1);
        let mut package = MonsterPackage {
            count,
            monster,
            hit_points: Vec::new(),
            hand_set: Vec::new(),
        };
        self.roll_hit_points(&mut package, rand);
        Some(package)
    }

    /// The race and the classes with their levels, as the encounter list
    /// shows an NPC (0x63bdda, 2.0 0x4c2620): the race (member 0x160),
    /// a space, then [`SheetRules::class_levels_text`]: "Dwarf F1",
    /// "Elf F4/M4".
    pub fn npc_title(&self, character: &Character) -> String {
        format!(
            "{} {}",
            character.data.race,
            self.sheet.class_levels_text(character)
        )
    }

    /// The name the encounter list gives an NPC package (0x63d415, 2.0
    /// 0x4b7520): the character's name, a space and its
    /// [title](Self::npc_title) when the package holds fewer than two
    /// individuals ("Borin Pedraforte Dwarf F1"; a nameless character
    /// keeps the space, " Human T5"), the title alone otherwise ("Human
    /// T1").
    pub fn npc_name(&self, package: &NpcPackage) -> String {
        let title = self.npc_title(&package.character);
        if package.count < 2 {
            format!("{} {title}", package.character.data.name)
        } else {
            title
        }
    }

    /// What one NPC of a package is worth (Expansion 0x43b133, 2.0
    /// 0x41ff10), see [`SheetRules::npc_experience`]. A character whose
    /// classes are not in the databases is worth 0.
    pub fn npc_experience(&self, character: &Character) -> i32 {
        self.sheet.npc_experience(character).unwrap_or(0)
    }

    /// Encounter Totals (0x647983).
    pub fn totals(&self, encounter: &Encounter) -> Totals {
        self.totals_with(encounter, encounter.prices())
    }

    /// [`totals`](Self::totals) with the prices of `prices`. One visitor
    /// (vtable 0x79e8e0) walks the treasure, then the items, then each
    /// monster's inventory and each NPC's nine bundles (0x647983), reset
    /// before each; the gold of each is its copper floored to gold, times
    /// the package's count.
    pub fn totals_with(&self, encounter: &Encounter, prices: Prices) -> Totals {
        let mut t = Totals::default();
        let mut add = |bundles: &[Bundle], times: i32| {
            let mut s = crate::treasure::Summary::default();
            for b in bundles {
                self.treasure.add_to_summary(b, prices, &mut s);
            }
            t.gold_value = t
                .gold_value
                .wrapping_add((s.value_cp / 100).wrapping_mul(times));
            t.treasure_xp = t.treasure_xp.wrapping_add(s.xp.wrapping_mul(times));
        };
        add(std::slice::from_ref(&encounter.treasure), 1);
        add(std::slice::from_ref(&encounter.items), 1);
        for p in &encounter.monsters {
            if let Ok(b) = Bundle::from_inventory(&p.monster.inventory) {
                add(&[b], p.count);
            }
        }
        for p in &encounter.npcs {
            let bundles: Vec<Bundle> = p
                .character
                .data
                .inventory
                .iter()
                .filter_map(|b| Bundle::from_inventory(b).ok())
                .collect();
            add(&bundles, p.count);
        }
        for p in &encounter.monsters {
            t.monster_xp = t
                .monster_xp
                .wrapping_add(p.monster.experience.wrapping_mul(p.count));
        }
        for p in &encounter.npcs {
            t.monster_xp = t
                .monster_xp
                .wrapping_add(self.npc_experience(&p.character).wrapping_mul(p.count));
        }
        t
    }
}

/// The experience of a creature of `hit_dice` hit dice (Expansion
/// 0x43b4df, 2.0 0x420230), the DMG's table: 7 below 1 hit die (or at 1
/// with a modifier below -1), then 15, 35, 65, 120, 175, 270, 420, 650 and
/// 975 for 1 to 9 (a positive modifier reads the next entry), 1,400 for 10,
/// 2,000 for 11 and 12, and 1,000 per hit die above 10 from 13 on.
pub fn experience_for_hit_dice(hit_dice: i32, modifier: i32) -> i32 {
    const TABLE: [i32; 11] = [7, 15, 35, 65, 120, 175, 270, 420, 650, 975, 1400];
    if hit_dice < 1 || (hit_dice == 1 && modifier < -1) {
        7
    } else if hit_dice < 10 {
        TABLE[(hit_dice + i32::from(modifier > 0)) as usize]
    } else if hit_dice == 10 {
        1400
    } else if hit_dice < 13 {
        2000
    } else {
        (hit_dice - 10).wrapping_mul(1000)
    }
}

/// Everything an NPC carries, its nine equipment groups in one bundle.
fn npc_inventory(character: &Character) -> Bundle {
    let mut all = Bundle::default();
    for b in &character.data.inventory {
        if let Ok(b) = Bundle::from_inventory(b) {
            for item in b.items {
                all.insert(item, true);
            }
        }
    }
    all
}
