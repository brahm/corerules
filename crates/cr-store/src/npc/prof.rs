//! Proficiencies and languages: nonweapon proficiencies (0x4d4a42), the
//! Player's Option traits (0x4c5dc9), weapon proficiencies (0x4c48a8) and
//! the languages (0x4c3f4d).

use cr_formats::parts::Part;

use super::Gen;
use super::data::{
    DISADVANTAGES, Klass, LANGUAGES, NONWEAPON, PartExt, RACIAL_ABILITIES, SPHERES, TRAITS, WEAPONS,
};
use super::program::Tx;
use super::program::{Level, NameRule};
use super::texts::*;

/// Intelligence (Knowledge) to bonus languages, 0x422376.
const INT_LANGS: [i32; 26] = [
    0, 0, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 4, 4, 5, 6, 7, 8, 9, 10, 11, 12, 15, 20,
];

/// 0x4d534b's proficiencies by class group rank (warrior, rogue,
/// psionicist, priest, wizard), Core Rules.
const GROUP_NWP_CORE: [&[Tx]; 5] = [
    &[BLIND_FIGHTING, RUNNING],
    &[TUMBLING, TIGHTROPE_WALKING],
    &[ENGINEERING],
    &[RELIGION, SPELLCRAFT, HERBALISM],
    &[SPELLCRAFT, READING_WRITING, ANCIENT_HISTORY],
];

/// The same in Player's Option.
const GROUP_NWP_PO: [&[Tx]; 5] = [
    &[BLIND_FIGHTING, ENDURANCE],
    &[TUMBLING, TIGHTROPE_WALKING],
    &[ENGINEERING],
    &[SPELLCRAFT, HERBALISM, RELIGION],
    &[SPELLCRAFT, READING_WRITING, ANCIENT_HISTORY],
];

/// 0x4388ba's sub-ability names, as (ability, sub-ability).
const SUB_NAMES: [(Tx, usize, usize); 12] = [
    (STRENGTH_STAMINA, 0, 0),
    (STRENGTH_MUSCLE, 0, 1),
    (DEXTERITY_AIM, 1, 0),
    (DEXTERITY_BALANCE, 1, 1),
    (CONSTITUTION_HEALTH, 2, 0),
    (CONSTITUTION_FITNESS, 2, 1),
    (INTELLIGENCE_REASON, 3, 0),
    (INTELLIGENCE_KNOWLEDGE, 3, 1),
    (WISDOM_INTUITION, 4, 0),
    (WISDOM_WILLPOWER, 4, 1),
    (CHARISMA_LEADERSHIP, 5, 0),
    (CHARISMA_APPEARANCE, 5, 1),
];

/// 0x43d163: the Player's Option class abilities found by name (the char
/// flags +0x1ec4..+0x1ee0).
#[derive(Debug, Clone, Copy, Default)]
pub struct AbilityNames {
    pub armored_wizard: bool,
    pub no_magical_weapons_or_armor: bool,
    pub no_miscellaneous_magical_items: bool,
    pub no_potions_oils_or_scrolls: bool,
    pub no_magical_armor: bool,
    pub limited_armor_5: bool,
    pub limited_armor_10: bool,
    pub limited_armor_15: bool,
}

/// The weapon proficiency stage's state (members of `CNPCGeneration`).
#[derive(Debug, Clone, Default)]
pub struct Weapons {
    pub m7c8: bool,
    pub m7d4: i32,
    pub m78c: usize,
    pub m790: bool,
    pub m7c4: usize,
    pub m794: i32,
    pub m7c0: bool,
    pub m7cc: i32,
    pub m7d0: i32,
    pub chosen: Vec<String>,
    /// +0x788: the kit's weapon of choice.
    pub s788: String,
    pub spec: Vec<String>,
    pub plain: Vec<String>,
    pub slots: i32,
    pub m2224: i32,
    /// +0x6fc: the lowest base cost of the classes.
    pub m6fc: i32,
    pub d8: Vec<String>,
    pub l4c: Vec<String>,
    pub l6c: Vec<String>,
    pub la8: Vec<String>,
    pub l30: Vec<String>,
    pub lec: Vec<String>,
    /// The last weapon the classification loop looked at (a stale
    /// pointer 0x4d9e36 reads later).
    pub last_weapon: Option<String>,
    pub l724: Vec<String>,
}

/// 0x660e0c: the weapon's name, or its base name (+0x428) for a variant.
pub fn name0(w: &Part) -> &str {
    if w.n(0x424) != 0 {
        w.name()
    } else {
        w.s(0x428)
    }
}

/// 0x6613ec: +0x3e4 in Core Rules when set, else +0x3b4.
fn damage_type(w: &Part, core: bool) -> &str {
    let s = w.s(0x3e4);
    if core && !s.is_empty() { s } else { w.s(0x3b4) }
}

/// 0x661802: the damage type contains P or S.
pub fn pierce_slash(w: &Part, core: bool) -> bool {
    let s = damage_type(w, core);
    s.contains('P') || s.contains('S')
}

/// 0x479ef2(tight, broad): the broad weapon group holds the tight one.
pub(crate) fn broad_has_tight(tight: i32, broad: i32) -> bool {
    if matches!(tight, 6 | 10 | 11 | 12 | 30 | 31) {
        return false;
    }
    match broad {
        2 => (2..=5).contains(&tight),
        3 => (7..=9).contains(&tight),
        4 => (13..=18).contains(&tight),
        5 => (19..=21).contains(&tight),
        6 => (22..=29).contains(&tight),
        7 => (32..=35).contains(&tight),
        _ => false,
    }
}

/// The broad group id of the swords (CPartDoc +0x234).
pub(crate) const BROAD_SWORDS: i32 = 6;

impl Gen<'_> {
    /// 0x4798c2 for the swords: one of the weapon's groups (+0x1cc) is a
    /// tight group (+0x248 ids) of the broad group.
    fn is_sword(&self, name: &str) -> bool {
        let tight = &self.d.tight_groups;
        self.d.find_in(WEAPONS, name).is_some_and(|w| {
            w.sa(0x1cc).iter().any(|g| {
                tight
                    .get(g)
                    .is_some_and(|&t| broad_has_tight(t, BROAD_SWORDS))
            })
        })
    }

    // ---- nonweapon proficiencies ----

    fn nwp_known(&self, name: &str) -> Option<usize> {
        self.nwp.iter().position(|n| n.0 == name)
    }

    /// 0x442516 (Skills & Powers only): no cost, no +0x480 and no
    /// sub-ability.
    fn nwp_forbidden(&self, p: Option<&Part>) -> bool {
        !self.core && p.is_some_and(|p| p.n(0x478) == 0 && p.n(0x480) == 0 && p.s(0x458).is_empty())
    }

    /// 0x4388ba: a sub-ability by its name (0 for any other text).
    fn sub_by_name(&self, name: &str) -> i32 {
        SUB_NAMES
            .iter()
            .find(|e| name == self.t(e.0))
            .map_or(0, |&(_, i, j)| self.abil_get(i, Some(j)))
    }

    /// 0x43776b
    pub(super) fn nwp_cost(&self, part: Option<&Part>) -> i32 {
        let Some(p) = part else { return 0 };
        let name = p.name();
        let core = self.core;
        let mut cost = if core { p.n(0x47c) } else { p.n(0x478) };
        let kit = self.kit();
        let kf = |o: u32| kit.is_some_and(|k| k.flag(o));
        let kw = kf(0x30f) || self.cflag(0x3044);
        let kr = kf(0x312) || self.cflag(0x3045);
        let kp = kf(0x310) || self.cflag(0x3046);
        let kz = kf(0x311) || self.cflag(0x3047);
        let kpsi = kf(0x313) || self.cflag(0x3048);
        let [fs, fd, fc, fi, fw, fch] =
            [0x3049, 0x304a, 0x304b, 0x304c, 0x304d, 0x304e].map(|o| self.cflag(o));
        let g = |x: i32| self.has_group(x);
        let mut ing = p.n(0x48c) != 0
            || (p.n(0x490) != 0 && (g(2) || kp))
            || (p.n(0x498) != 0 && (g(0) || kw))
            || (p.n(0x49c) != 0 && (g(3) || kz))
            || (p.n(0x494) != 0 && (g(1) || kr))
            || (p.n(0x4a0) != 0 && (g(4) || kpsi));
        if !ing {
            let a = p.s(0x460);
            ing = [
                (STRENGTH, fs),
                (DEXTERITY, fd),
                (CONSTITUTION, fc),
                (WISDOM, fw),
                (INTELLIGENCE, fi),
                (CHARISMA, fch),
            ]
            .iter()
            .find(|e| a == self.t(e.0))
            .is_some_and(|e| e.1);
        }
        if !ing && kit.is_some_and(|k| k.sa(0x2bc).iter().any(|n| n == name)) {
            ing = true;
        }
        if !ing {
            cost += if core { 1 } else { 2 };
        }
        if !core {
            // One less when the kit recommends it (+0x258); each relevant
            // sub-ability (+0x458, +0x45c) below 9 adds the difference.
            if kit.is_some_and(|k| k.sa(0x258).iter().any(|n| n == name)) {
                cost -= 1;
            }
            for off in [0x458, 0x45c] {
                let v = match self.sub_by_name(p.s(off)) {
                    0 => 9,
                    v => v,
                };
                if v < 9 {
                    cost += 9 - v;
                }
            }
        }
        if self.class_ability_any(|ca| ca.s(0x718) == name) {
            cost = 0;
        }
        if let Some(kit) = kit {
            if cost > 0 && kit.s(0xa4) == name {
                cost = 0;
            }
            // 0x4381c8(name, 0x43fac6): the kit's +0x2f8 objects up to the
            // highest class level.
            let top = self.char_level();
            if cost > 0 && kit.free_nwp.iter().any(|(n, l)| n == name && *l <= top) {
                cost = 0;
            }
            if cost > 0 && self.nwp_bonus(p) {
                cost = 0;
            }
        }
        cost.max(0)
    }

    /// 0x440ddf: proficiencies the classes and kit grant: class +0x2fa0,
    /// char +0x1944 (empty here), the class's level proficiencies
    /// (0x6684f0: kind 0 up to the class level; outside Player's Option
    /// only for a proficiency without +0x75c), char +0x1e28 (filled only by
    /// the sheet), then the kit's +0xa4. (Class +0x3528 is read only by
    /// the sheet's score code 0x438ca1.)
    fn nwp_bonus(&self, p: &Part) -> bool {
        let name = p.name();
        for (k, &level) in self.classes.iter().zip(&self.levels) {
            if k.sa(0x2fa0).iter().any(|n| n == name) {
                return true;
            }
            if k.level_profs.iter().any(|(n, l, kind)| {
                *kind == 0 && *l <= level && n == name && (!self.core || p.n(0x75c) == 0)
            }) {
                return true;
            }
        }
        self.kit().is_some_and(|k| k.s(0xa4) == name)
    }

    /// Class g's level proficiencies of kind 0 up to its level (0x4420f1,
    /// 0x4d3c02).
    fn level_profs(&self, g: usize) -> Vec<String> {
        let level = self.levels[g];
        self.classes[g]
            .level_profs
            .iter()
            .filter(|(_, l, kind)| *l <= level && *kind == 0)
            .map(|(n, ..)| n.clone())
            .collect()
    }

    fn nwp_add(&mut self, name: &str, cost: i32) {
        self.nwp_add_extra(name, cost, 0);
    }

    /// 0x4300b5(name, cost, extra).
    fn nwp_add_extra(&mut self, name: &str, cost: i32, extra: i32) {
        self.nwp.push((name.to_owned(), cost, extra));
    }

    /// 0x4d4e81
    fn nwp_take_free(&mut self, name: &str, free: bool) -> i32 {
        let Some(p) = self.d.find(name) else {
            return -1;
        };
        if self.nwp_forbidden(Some(p)) {
            return -1;
        }
        let known = self.nwp_known(name).is_some();
        if free && known && p.n(0x75c) != 0 {
            return -2;
        }
        if !known {
            let cost = if free { 0 } else { self.nwp_cost(Some(p)) };
            self.nwp_add(name, cost);
            return cost;
        }
        -1
    }

    /// 0x4d5c98: the language pool (0 in Core Rules).
    fn nwp_from_int_pool(&mut self, name: &str) -> bool {
        if self.lang_pool < 1 {
            return false;
        }
        if let Some(p) = self.d.find_in(NONWEAPON, name)
            && (p.s(0x458).contains(self.t(INTELLIGENCE))
                || p.s(0x45c).contains(self.t(INTELLIGENCE)))
            && p.n(0x478) <= self.lang_pool
        {
            self.lang_pool -= p.n(0x478);
            return true;
        }
        false
    }

    /// 0x4d5036: pays from the slots.
    fn nwp_learn(&mut self, name: &str) -> i32 {
        if self.nwp_known(name).is_some() {
            return -1;
        }
        let Some(p) = self.d.find(name) else {
            return -1;
        };
        if self.nwp_forbidden(Some(p)) {
            return -1;
        }
        let cost = self.nwp_cost(Some(p));
        if self.slots < cost {
            return -1;
        }
        self.nwp_add(name, cost);
        if !self.nwp_from_int_pool(name) {
            self.slots -= cost;
        }
        cost
    }

    /// The bonus languages Knowledge gives (0x422376).
    pub(super) fn int_languages(&self) -> i32 {
        INT_LANGS[self.knowledge().clamp(0, 25) as usize]
    }

    /// 0x4382d2, Core Rules branch.
    fn nwp_slots_core(&self) -> i32 {
        let kit = self.kit();
        let k318 = kit.map_or(0, |k| k.i(0x318));
        let from_kit = kit.is_some() && k318 >= 1;
        let (mut init, mut per, mut lvl, mut inc, mut extra) = (0, 100_000, 0, 0, 0);
        let dual = self.dual();
        for (k, &level) in self.classes.iter().zip(&self.levels) {
            if !dual {
                init = init.max(k.v(0xc0));
                per = per.min(k.v(0xc4));
                lvl = lvl.max(level);
                inc = inc.max(k.c8);
            } else {
                init += k.v(0xc0);
                extra += level.checked_div(k.v(0xc4)).unwrap_or(0) * inc;
            }
        }
        if from_kit {
            init = k318;
        }
        if kit.is_some_and(|k| k.flag(0x30c)) {
            init += 1;
            per = 3;
            extra = 0;
            if lvl > 6 {
                lvl = 0;
            }
        }
        if per < 1 {
            per = 1;
        }
        extra + init + lvl.div_euclid(per) * inc + self.int_languages()
    }

    /// 0x4d4a42: the slots (Core Rules) or the character points left and
    /// the class's +0xbc slots (Player's Option, with the language pool),
    /// then the proficiencies.
    pub fn st_nwp(&mut self) {
        self.m784 = 0;
        let s34 = if self.core {
            self.nwp_slots_core()
        } else {
            self.classes.iter().map(|k| k.v(0xbc)).max().unwrap_or(0)
        };
        if self.kit().is_some_and(|k| k.flag(0x44e)) {
            self.m784 = s34 / 2;
        }
        self.slots = s34 - self.m784;
        if self.core {
            self.lang_pool = 0;
        } else {
            self.slots += self.po_cp_left();
            self.lang_pool = self.int_languages();
        }
        self.nwp_class_free();
        self.nwp_auto_zero();
        self.nwp_class_lists();
        self.nwp_kit_lists();
        let mut spent = self.nwp_bonus_lists();
        if !self.core {
            let always = self.slots < 2;
            self.slots += self.po_disadvantage(always);
        }
        if !self.languages.iter().any(|l| l == self.t(COMMON)) {
            let r = self.nwp_learn(self.t(MODERN_LANGUAGES));
            if r > -1 {
                spent += r;
            }
        }
        spent += self.nwp_kit_random();
        if spent < s34 {
            self.nwp_group_defaults();
        }
        self.nwp_random();
    }

    /// The character points before the proficiencies in Player's Option
    /// (generator +0x6ec): the race's (+0xa8) less the subrace's package
    /// (+0xe0) (0x4c7b37), plus each class's (+0x54) less its class
    /// abilities (+0x308, back +0x220) and schools and spheres (0x4c7cb2).
    fn po_cp_left(&self) -> i32 {
        let mut left = self.race.unknown_0xa8 - self.subrace.unknown_0xe0;
        for (k, abilities) in self.classes.iter().zip(&self.class_abilities) {
            let spent: i32 = abilities.iter().map(|p| p.n(0x308) - p.n(0x220)).sum();
            left += k.v(0x54) - spent - self.school_sphere_cp(k);
        }
        left
    }

    /// 0x59d3c7: char +0x21f8 (schools, +0x2760: 15 each for a wizardly
    /// priest, else 5) plus +0x21e4 (spheres, none with +0x2784: 15 each
    /// for a priestly wizard, else the sphere part's +0x308 for a major one
    /// (+0x2738) and +0x218 for a minor one (+0x274c)).
    fn school_sphere_cp(&self, k: &Klass) -> i32 {
        let [_, _, priestly, wizardly, no_spheres] = k.i2774.map(|v| v != 0);
        let mut cp = k.sa(0x2760).len() as i32 * if wizardly { 15 } else { 5 };
        if !no_spheres {
            for (off, member) in [(0x2738, 0x308), (0x274c, 0x218)] {
                for n in k.sa(off) {
                    cp += if priestly {
                        15
                    } else {
                        self.d.find_in(SPHERES, n).map_or(0, |p| p.n(member))
                    };
                }
            }
        }
        cp
    }

    /// 0x4c5ca5 (Player's Option): unless `always`, 1 in 4 none; else a
    /// random disadvantage (char +0x1844), whose points (+0x220) it
    /// returns.
    fn po_disadvantage(&mut self, always: bool) -> i32 {
        if !always && self.between(1, 4) == 1 {
            return 0;
        }
        let d = self.d;
        let list = &d.parts[DISADVANTAGES];
        if list.is_empty() {
            return 0;
        }
        let p = &list[(self.between(1, list.len() as i32) - 1) as usize];
        self.disadvantages.push(p.name().to_owned());
        p.n(0x220)
    }

    /// 0x4c5dc9 (Player's Option): up to 3 of the kit's traits (+0xe4) at
    /// random while points remain, then, with fewer than 2, 1d4 of all the
    /// traits while more than 2 points remain; each costs its +0x308.
    pub fn st_traits(&mut self) {
        if self.core {
            return;
        }
        let d = self.d;
        let list = self.kit().map_or(&[][..], |k| k.sa(0xe4));
        let n = list.len() as i32;
        let want = n.min(3);
        let (mut got, mut tries) = (0, 0);
        while got < want && self.slots > 0 && tries < n + 50 {
            let name = &list[self.between(0, n - 1) as usize];
            if !self.traits.contains(name) {
                self.traits.push(name.clone());
                let Some(p) = d.find(name) else { return };
                self.slots -= p.n(0x308);
                got += 1;
            }
            tries += 1;
        }
        if got < 2 && self.slots > 0 {
            let all = &d.parts[TRAITS];
            let k = self.between(1, 4).min(all.len() as i32);
            let mut got = 0;
            while got < k && self.slots > 2 {
                let p = &all[self.between(0, all.len() as i32 - 1) as usize];
                if !self.traits.iter().any(|t| t == p.name()) {
                    self.traits.push(p.name().to_owned());
                    self.slots -= p.n(0x308);
                    got += 1;
                }
            }
        }
    }

    /// 0x4420f1: every class's +0x2fa0 list, then every class's level
    /// proficiencies, each at its cost when that is below 1; then the
    /// kit's +0xa4.
    fn nwp_class_free(&mut self) {
        let d = self.d;
        let mut names: Vec<String> = Vec::new();
        for k in &self.classes {
            names.extend(k.sa(0x2fa0).iter().cloned());
        }
        for g in 0..self.classes.len() {
            names.extend(self.level_profs(g));
        }
        for n in &names {
            let p = d.find_in(NONWEAPON, n);
            if p.is_some() && !self.nwp_forbidden(p) && self.nwp_known(n).is_none() {
                let cost = self.nwp_cost(p);
                if cost < 1 {
                    self.nwp_add(n, cost);
                }
            }
        }
        if let Some(kit) = self.kit() {
            let s = kit.s(0xa4);
            if !s.is_empty() {
                let p = d.find_in(NONWEAPON, s);
                let cost = self.nwp_cost(p);
                if !self.nwp_forbidden(p) {
                    self.nwp_add(s, cost);
                }
            }
        }
    }

    /// 0x4d9262: every proficiency that costs nothing.
    fn nwp_auto_zero(&mut self) {
        let d = self.d;
        for p in &d.parts[NONWEAPON] {
            if self.core && p.n(0x75c) != 0 {
                self.lang_copies(p);
            }
            if self.nwp_cost(Some(p)) == 0
                && self.nwp_known(p.name()).is_none()
                && !(!self.core && self.nwp_forbidden(Some(p)))
            {
                self.nwp_add(p.name(), 0);
            }
        }
    }

    /// 0x4d9527 (Core Rules, a language-teaching proficiency): each class
    /// whose level proficiencies (any kind, up to its level) name it more
    /// often than recorded in char +0x1e3c gets the missing copies (cost
    /// 0, the proficiency's cost as the third member), and the count is
    /// recorded.
    fn lang_copies(&mut self, p: &Part) {
        let name = p.name();
        for g in 0..self.classes.len() {
            let level = self.levels[g];
            let count = self.classes[g]
                .level_profs
                .iter()
                .filter(|(n, l, _)| *l <= level && n == name)
                .count() as i32;
            let had = self
                .lang_counts
                .iter()
                .find(|(c, n, _)| *c == g && n == name)
                .map_or(0, |e| e.2);
            if count > 0 && had < count {
                for _ in 0..count - had {
                    let cost = self.nwp_cost(Some(p));
                    self.nwp_add_extra(name, 0, cost);
                }
                match self
                    .lang_counts
                    .iter_mut()
                    .find(|(c, n, _)| *c == g && n == name)
                {
                    Some(e) => e.2 = count,
                    None => self.lang_counts.push((g, name.to_owned(), count)),
                }
            }
        }
    }

    /// 0x4d3c02: every class's +0x2fa0 list, then every class's level
    /// proficiencies, free.
    fn nwp_class_lists(&mut self) {
        for k in self.classes.clone() {
            for n in k.sa(0x2fa0) {
                self.nwp_take_free(n, true);
            }
        }
        for g in 0..self.classes.len() {
            for n in self.level_profs(g) {
                self.nwp_take_free(&n, true);
            }
        }
    }

    /// 0x4d3e6c: the kit's +0xa4, then each option group of +0x330.
    fn nwp_kit_lists(&mut self) {
        let Some(kit) = self.kit() else { return };
        let s = kit.s(0xa4);
        if !s.is_empty() {
            self.nwp_take_free(s, true);
        }
        for o in &kit.nwp_options {
            let opts = &o.names;
            let n = opts.len() as i32;
            if n == 1 {
                self.nwp_take_free(&opts[0], true);
            } else if n > 1 {
                let want = o.count.min(n);
                if want == n {
                    for name in opts {
                        if self.nwp_take_free(name, true) == -2 {
                            // A known language-teaching proficiency: Core
                            // Rules adds it again at cost 0; Player's
                            // Option teaches one more language instead.
                            if self.core {
                                self.nwp_add(name, 0);
                            } else {
                                self.nwp_kit_language(name);
                            }
                        }
                    }
                } else {
                    let (mut got, mut tries) = (0, 0);
                    while got < want && tries < n + 25 {
                        let name = &opts[self.between(0, n - 1) as usize];
                        if self.nwp_take_free(name, true) > -1 {
                            got += 1;
                        }
                        tries += 1;
                    }
                }
            }
        }
    }

    /// 0x4d45df: class +0x2fcc and kit +0x280 (learned at their cost in
    /// Core Rules, taken and paid from the points in Player's Option), and
    /// the kit's level proficiency +0x31c.
    fn nwp_bonus_lists(&mut self) -> i32 {
        let mut spent = 0;
        let mut names: Vec<String> = Vec::new();
        for k in &self.classes {
            names.extend(k.sa(0x2fcc).iter().cloned());
        }
        let kit = self.kit();
        names.extend(kit.map_or(&[][..], |k| k.sa(0x280)).iter().cloned());
        for n in &names {
            let r = if self.core {
                self.nwp_learn(n)
            } else {
                let p = self.d.find_in(NONWEAPON, n);
                if p.is_none() || self.nwp_forbidden(p) {
                    continue;
                }
                let r = self.nwp_take_free(n, false);
                if r > -1 && !self.nwp_from_int_pool(n) {
                    self.slots -= r;
                }
                r
            };
            if r > -1 {
                spent += r;
            }
        }
        let Some(kit) = kit else { return spent };
        let s = kit.s(0x31c);
        if kit.i(0x320) <= self.m738 && !s.is_empty() {
            let r = self.nwp_take_free(s, false);
            if r > -1 {
                if !self.nwp_from_int_pool(s) {
                    self.slots -= r;
                }
                spent += r;
            }
        }
        spent
    }

    /// 0x4d43cc: the kit's recommended proficiencies (+0x258).
    fn nwp_kit_random(&mut self) -> i32 {
        if self.slots < 1 {
            return 0;
        }
        let list = self.kit().map_or(&[][..], |k| k.sa(0x258));
        // Rolled and only used as a cap.
        self.between(1, self.slots);
        let n = list.len() as i32;
        let (mut tries, mut total) = (0, 0);
        if n > 0 {
            while self.slots > 0 && tries < n + 50 {
                tries += 1;
                let name = &list[self.between(0, n - 1) as usize];
                let p = self.d.find(name);
                if p.is_some() && !self.nwp_forbidden(p) && self.nwp_known(name).is_none() {
                    let r = self.nwp_learn(name);
                    if r != -1 {
                        total += r;
                    }
                }
            }
        }
        total
    }

    /// 0x4d534b: the proficiencies of the highest-ranked class group
    /// (warrior < rogue < psionicist < priest < wizard).
    fn nwp_group_defaults(&mut self) {
        let mut k = 0;
        for c in &self.classes {
            let rank = match c.group {
                0 => 0,
                1 => 1,
                2 => 3,
                3 => 4,
                4 => 2,
                _ => -1,
            };
            if rank > k {
                k = rank;
            }
        }
        let lists = if self.core {
            GROUP_NWP_CORE
        } else {
            GROUP_NWP_PO
        };
        for &n in lists[k as usize] {
            self.nwp_learn(self.t(n));
        }
    }

    /// 0x4d6110: any proficiency of `Parts.dat` the kit does not bar.
    fn nwp_random(&mut self) {
        let d = self.d;
        let barred = self.kit().map_or(&[][..], |k| k.sa(0x26c));
        let list = &d.parts[NONWEAPON][..d.db_count[NONWEAPON]];
        let n = list.len() as i32;
        let mut tries = 0;
        if n > 0 {
            while self.slots > 0 && tries < 50 {
                tries += 1;
                let p = &list[self.between(0, n - 1) as usize];
                let name = p.name();
                if barred.iter().any(|b| b == name) {
                    continue;
                }
                if !self.nwp_forbidden(Some(p)) && self.nwp_known(name).is_none() {
                    self.nwp_learn(name);
                }
            }
        }
    }

    // ---- weapon proficiencies ----

    /// 0x4d7d99: a missile weapon (+0x3bc) that needs no ammunition
    /// (+0x3c0) and is none of the program's guns and engines passes a
    /// kit's +0x3fc list.
    fn kit_missile(&self, w: &Part) -> bool {
        if w.n(0x3bc) == 0 || w.n(0x3c0) != 0 {
            return false;
        }
        let u = w.name().to_uppercase();
        !self
            .d
            .program
            .missile_words
            .iter()
            .any(|k| u.contains(k.as_str()))
    }

    /// 0x4d8040: a club-like weapon (the upper-cased name holds one of the
    /// program's club words).
    fn is_club(&self, name: &str) -> bool {
        let u = name.to_uppercase();
        self.d
            .program
            .club_words
            .iter()
            .any(|w| u.contains(w.as_str()))
    }

    /// Runs the straight-line name tests of 0x4ce3d6 / 0x4d6dc6.
    fn run_name_rules(&self, rules: &[NameRule], name: &str, hit: i32, end: i32) -> Option<i32> {
        let mut i = 0;
        while i < rules.len() {
            match &rules[i] {
                NameRule::Stop => return None,
                NameRule::Eq(s) => {
                    if name == s {
                        return Some(hit);
                    }
                }
                NameRule::Find(s) => {
                    if name.contains(s.as_str()) {
                        return Some(hit);
                    }
                }
                NameRule::Race {
                    parent,
                    equal,
                    race,
                    find,
                } => {
                    let v = if *parent {
                        self.race.unknown_0x188.as_str()
                    } else {
                        self.race.name.as_str()
                    };
                    if (v == race) == *equal && name.contains(find.as_str()) {
                        return Some(hit);
                    }
                }
                NameRule::Gate { when, to } => {
                    let ok = match *when {
                        Level::Above(k) => self.m738 > k,
                        Level::Below(k) => self.m738 < k,
                    };
                    if ok {
                        match *to {
                            Some(t) => {
                                i = t;
                                continue;
                            }
                            None => return Some(end),
                        }
                    }
                }
            }
            i += 1;
        }
        Some(end)
    }

    /// 0x4ce3d6: true unless the upper-cased name hits one of the
    /// program's exclusions; user weapons always pass.
    pub(super) fn common_weapon(&self, name: &str) -> bool {
        if self.d.user_weapon(name) {
            return true;
        }
        self.run_name_rules(&self.d.program.common_rules, &name.to_uppercase(), 0, 1) != Some(0)
    }

    /// 0x4d6dc6: the weapon is excluded.
    pub(super) fn excluded_weapon(&self, w: &Part) -> bool {
        let name = w.name();
        if let Some(r) = self.run_name_rules(&self.d.program.excluded_rules, name, 1, 0) {
            return r != 0;
        }
        let Some(kit) = self.kit() else { return true };
        if !kit.sa(0x384).iter().any(|n| n == name) && self.m738 <= 1 && kit.flag(0x76) {
            return true;
        }
        if kit.flag(0x79) && w.n(0x3c0) != 0 {
            return true;
        }
        if self.m6f[1] && w.n(0x3b8) == 0 {
            return true;
        }
        if self.m6f[3] && w.n(0x448) == 0 {
            return true;
        }
        false
    }

    /// 0x669550(class, name)
    fn class_allows(&mut self, k: &super::data::Klass, name: &str) -> bool {
        if k.s3000.as_deref() == Some("Any") {
            return true;
        }
        let Some(w) = self.d.find_in(WEAPONS, name) else {
            return false;
        };
        if k.sa(0x3004).iter().any(|n| n == name0(w)) {
            return true;
        }
        if k.flag(0x27a0) && pierce_slash(w, self.core) {
            return false;
        }
        // 0x669550: unless the class takes only its list, a damage type
        // of "none", or one its +0x3000 text holds (CString::Find, so an
        // empty damage type too), is allowed.
        let list = k.s3000.as_deref().unwrap_or("");
        if list == self.t(ONLY_FROM_LIST_BELOW) {
            return false;
        }
        let damage = damage_type(w, self.core);
        damage == self.t(NONE_DAMAGE) || list.contains(damage)
    }

    /// 0x440996
    pub(super) fn any_class_allows(&mut self, name: &str) -> bool {
        for k in self.classes.clone() {
            if self.class_allows(k, name) {
                return true;
            }
        }
        false
    }

    /// Shared core of 0x4400fa and 0x43d7bc for a part of type `t`: no
    /// class may use it. `armor` enables the +0x224 armor test.
    pub(super) fn barred(&self, p: &Part, t: i32, armor: bool) -> bool {
        let barred = p.sa(0x82c);
        let a279d = self.cflag(0x279d);
        let (mut ok_some, mut f48ac) = (false, false);
        for k in &self.classes {
            let mut found = false;
            if armor {
                if !f48ac {
                    f48ac = k.flag(0x48ac);
                }
                if p.n(0x224) != 0
                    && !f48ac
                    && k.sa(0x3018)
                        .iter()
                        .any(|s| !s.is_empty() && barred.contains(s))
                {
                    found = true;
                }
            }
            if barred.contains(&k.name) {
                found = true;
            }
            if !found {
                ok_some = true;
                break;
            }
        }
        if armor && f48ac {
            ok_some = true;
        }
        let a38 = a279d && p.n(0x4c0) == 0;
        let (mut f20, mut f44) = (false, false);
        if t == 0 || t == 1 {
            let (o20, o44) = if t == 0 {
                (0x81c, 0x820)
            } else {
                (0x824, 0x828)
            };
            for ca in self.class_abilities.iter().flatten() {
                if ca.n(o20) != 0 && p.n(0x4c8) == 0 {
                    f20 = true;
                }
                if ca.n(o44) != 0 && p.n(0x4cc) == 0 {
                    f44 = true;
                }
            }
        }
        if a279d && self.classes.len() == 1 && p.n(0x4c0) != 0 {
            ok_some = false;
        }
        if self.has_group(4) {
            if self.core && p.n(0x4c8) == 0 {
                f20 = true;
            }
            if self.classes.len() == 1 && !f44 && !f20 {
                ok_some = false;
            }
        }
        !(f44 || f20 || a38 || ok_some)
    }

    /// 0x43d163: the class abilities' names (CString::Find) that set the
    /// char flags +0x1ec4..+0x1ee0 (Player's Option).
    pub(super) fn ability_names(&self) -> AbilityNames {
        let mut f = AbilityNames::default();
        for ca in self.class_abilities.iter().flatten() {
            let n = ca.name();
            let has = |tx| n.contains(self.t(tx));
            f.armored_wizard |= has(ARMORED_WIZARD);
            f.no_magical_weapons_or_armor |= has(NO_MAGICAL_WEAPONS_OR_ARMOR);
            f.no_miscellaneous_magical_items |= has(NO_MISCELLANEOUS_MAGICAL_ITEMS);
            f.no_potions_oils_or_scrolls |= has(NO_POTIONS_OILS_OR_SCROLLS);
            f.no_magical_armor |= has(NO_MAGICAL_ARMOR);
            f.limited_armor_5 |= has(WARRIOR_LIMITED_ARMOR_5);
            f.limited_armor_15 |= has(WARRIOR_LIMITED_ARMOR_15);
            f.limited_armor_10 |= has(WARRIOR_LIMITED_ARMOR_10);
        }
        f
    }

    /// The Player's Option class abilities that bar weapons (0x43d163
    /// sets char +0x1eb0/4/8 from +0x7c0/4/8, the +0x6f5..+0x6f7 of
    /// 0x4c7cb2): 0x20 unless +0x3b8, 0x21 for piercing or slashing, 0x22
    /// unless +0x448; never for a weapon in the WP list (0x4321ac, `known`).
    pub(super) fn po_ability_bar(&self, w: &Part, known: bool) -> i32 {
        if known {
            0
        } else if self.m6f[1] && w.n(0x3b8) == 0 {
            0x20
        } else if self.m6f[2] && pierce_slash(w, false) {
            0x21
        } else if self.m6f[3] && w.n(0x448) == 0 {
            0x22
        } else {
            0
        }
    }

    /// 0x4400fa(char, w): 0 = usable.
    fn usable_0x4400fa(&self, w: &Part) -> i32 {
        if self.barred(w, 0, false) {
            return 0x1e;
        }
        if self.cflag(0x27a0) && pierce_slash(w, self.core) {
            return 0x1e;
        }
        if !self.core {
            let r = self.po_ability_bar(w, false);
            if r != 0 {
                return r;
            }
        }
        if w.s(0x1e0) == self.race.name {
            return 0x1f;
        }
        if self
            .kit()
            .is_some_and(|k| k.sa(0xbc).iter().any(|n| n == name0(w)))
        {
            return 0x29;
        }
        0
    }

    /// 0x44681a: the kit grants the weapon: its +0x470 objects up to the
    /// highest class level (0x443e4f), else its +0x484 list (0x4454c8).
    pub(super) fn kit_grants(&self, n: &str) -> bool {
        let Some(kit) = self.kit() else { return false };
        let top = self.char_level();
        kit.free_weapons.iter().any(|(w, l)| *l <= top && w == n)
            || kit.sa(0x484).iter().any(|x| x == n)
    }

    /// 0x43d7bc(char, w, 0x377) for a weapon: 0 = usable.
    fn usable_0x43d7bc(&mut self, w: &Part) -> i32 {
        if w.s(0x1e0) == self.race.name {
            return 0x1f;
        }
        let n = name0(w);
        // (0x468356 would test a name shared with another part type; every
        // weapon examined here has +0x424.)
        if self.kit_grants(n) {
            return 0;
        }
        if !self.any_class_allows(w.name()) {
            return 0x1e;
        }
        let kit = self.kit();
        if kit.is_some_and(|k| k.sa(0x620).iter().any(|x| x == n)) {
            return 0x29;
        }
        // (0x4321ac, the weapon list, is still empty here.)
        if self.barred(w, 0, true) || (self.cflag(0x27a0) && pierce_slash(w, self.core)) {
            return 0x1e;
        }
        if !self.core {
            let r = self.po_ability_bar(w, false);
            if r != 0 {
                return r;
            }
        }
        if kit.is_some_and(|k| k.sa(0xbc).iter().any(|x| x == n)) {
            return 0x29;
        }
        0
    }

    /// 0x4d0217 (Core Rules: 0, 1 or 999; in Player's Option a weapon no
    /// class may use costs 1 more, 2 for a rogue, 3 with +0x4d0).
    pub(super) fn wp_cost(&mut self, name: &str) -> i32 {
        let d = self.d;
        for n in &self.racial_abilities {
            let Some(p) = d.find_in(RACIAL_ABILITIES, n) else {
                continue;
            };
            if name == p.s(0x574) && self.m738 >= p.n(0x53c) {
                return 0;
            }
            if name == p.s(0x578) && self.m738 >= p.n(0x540) {
                return 0;
            }
        }
        let mut cost = self.wp.m6fc;
        let Some(w) = d.find_in(WEAPONS, name) else {
            return 999;
        };
        let Some(kit) = self.kit() else { return 999 };
        // The kit's +0x470 weapons are free from their level (+0x738).
        if kit
            .free_weapons
            .iter()
            .any(|(w, l)| w == name && *l <= self.m738)
        {
            return 0;
        }
        if kit.flag(0x444) || kit.sa(0x384).iter().any(|n| n == name) {
            cost -= 1;
        }
        let barred = w.sa(0x82c);
        let some = self.classes.iter().any(|k| !barred.contains(&k.name));
        let f24 = self.m6f[4] && w.n(0x4c8) == 0;
        let f4c = self.m6f[4] && w.n(0x4cc) == 0;
        if !(some || f24 || f4c) {
            if self.core {
                return 999;
            }
            cost += if !self.has_group(3) {
                1
            } else if w.n(0x4d0) != 0 {
                3
            } else {
                2
            };
        }
        if self.core && cost > 0 {
            cost = 1;
        }
        cost.max(0)
    }

    /// 0x43a17e
    fn can_specialize(&self) -> bool {
        if self.kit().is_some_and(|k| k.flag(0x518)) {
            return true;
        }
        let top = self.char_level();
        if self.cflag(0x2792) {
            return self.classes.len() == 1 || top > 1;
        }
        if self.has_group(0) {
            return top > 2;
        }
        if self.has_group(2) {
            return top > 4;
        }
        if self.has_group(1) || self.has_group(4) {
            return top > 5;
        }
        if self.has_group(3) {
            return top > 6;
        }
        false
    }

    /// 0x4d98fb: specialization cost, Core Rules.
    fn spec_cost_core(&self, name: &str) -> i32 {
        if name.is_empty() {
            return 1;
        }
        if let Some(kit) = self.kit() {
            if kit.sa(0x53c).iter().any(|n| n == name) {
                return 0;
            }
            if kit.flag(0x5d4) {
                return 1;
            }
        }
        // A tight group with id 6 (the bows).
        if let Some(w) = self.d.find_in(WEAPONS, name)
            && w.sa(0x1cc)
                .iter()
                .any(|g| self.d.tight_groups.get(g) == Some(&6))
        {
            return 2;
        }
        1
    }

    /// 0x43a072: specialization cost, Player's Option.
    fn spec_cost_po(&self) -> i32 {
        if self.cflag(0x2791) {
            return if self.classes.len() == 1 { 2 } else { 4 };
        }
        [(0, 4), (2, 6), (1, 8), (4, 8), (3, 10)]
            .iter()
            .find(|&&(g, _)| self.has_group(g))
            .map_or(i32::MAX, |&(_, c)| c)
    }

    /// 0x59e778 in Player's Option: the weapon proficiency pool (char
    /// +0x2220), the kit's +0x454 when set, else the classes' highest
    /// +0xcc; plus the kit's +0x448.
    fn wp_pool_po(&self) -> i32 {
        let kit = self.kit();
        let mut v = kit.map_or(-1, |k| k.i_or(0x454, -1));
        if v <= -1 {
            v = self.classes.iter().map(|k| k.v(0xcc)).fold(0, i32::max);
        }
        v + kit.map_or(0, |k| k.i_or(0x448, 0))
    }

    /// 0x4397d1 with an empty weapon list.
    fn wp_slots_core(&self) -> i32 {
        let kit = self.kit();
        let ki = |o: u32, dflt: i32| kit.map_or(dflt, |k| k.i_or(o, dflt));
        let b44c = kit.is_some_and(|k| k.flag(0x44c));
        let i458 = ki(0x458, -1);
        let i45c = ki(0x45c, -1);
        let (mut init, mut per, mut lvl, mut cnt, mut div) = (0i32, i32::MAX, 0i32, 0i32, 0i32);
        let sumd = self.cflag(0x486d);
        let dual = self.dual();
        for (k, &l) in self.classes.iter().zip(&self.levels) {
            if dual && k.v(0xd8) != 0 {
                init += k.v(0xd4) + l.div_euclid(k.v(0xd8));
            } else if !sumd {
                init = init.max(k.v(0xd4));
                per = per.min(k.v(0xd8));
                lvl = lvl.max(l);
            } else {
                init += k.v(0xd4);
                per = per.wrapping_add(k.v(0xd8));
                lvl = lvl.max(l);
            }
            if b44c {
                cnt += i32::from(l > 0) + i32::from(l > 2) + i32::from(l > 5);
            }
            if i458 > 0 && l > i458 {
                div = l / i458;
            }
        }
        let i454 = ki(0x454, -1);
        if i454 > -1 {
            init = i454;
        }
        let n = self.classes.len() as i32;
        if !dual && n > 1 {
            cnt = cnt.div_euclid(n);
            div = div.div_euclid(n);
        }
        let mut s = if b44c {
            cnt
        } else if i458 < 1 {
            if per != 0 {
                init + lvl.div_euclid(per)
            } else {
                0
            }
        } else {
            init + div
        };
        if i45c != -1 && self.char_level() < i45c {
            s = init;
        }
        s += ki(0x448, 0);
        if ki(0x468, 0) != 0 && ki(0x46c, 0) <= self.char_level() {
            s += ki(0x468, 0);
        }
        s
    }

    /// 0x4c48a8
    pub fn st_wp(&mut self) {
        let d = self.d;
        let kit = self.kit();
        let ksa = |o: u32| kit.map_or(&[][..], |k| k.sa(o));
        let kflag = |o: u32| kit.is_some_and(|k| k.flag(o));
        self.wp = super::prof::Weapons {
            m7c8: !ksa(0x410).is_empty() || !ksa(0x4f4).is_empty(),
            m78c: ksa(0x398).len(),
            m790: kflag(0x465),
            m7c4: ksa(0x53c).len(),
            ..Default::default()
        };
        self.wp.slots = if self.core {
            self.wp_slots_core()
        } else {
            self.wp_pool_po()
        } + self.m784;
        self.wp.m6fc = self.classes.iter().map(|k| k.v(0xd0)).min().unwrap_or(0);
        let (sa4b8, sa3fc, sa4e0, sa3e8) = (ksa(0x4b8), ksa(0x3fc), ksa(0x4e0), ksa(0x3e8));
        let has = |l: &[String], n: &str| l.iter().any(|x| x == n);
        // The kit's option groups (+0x568).
        let mut l4c: Vec<String> = Vec::new();
        for o in kit.map_or(&[][..], |k| &k.wp_options[..]) {
            let names = &o.names;
            let n = names.len() as i32;
            if n < 2 {
                l4c.push(kit_option_label(o.count, names));
                continue;
            }
            let want = n.min(o.count);
            let (mut got, mut tries) = (0, 0);
            while got < want && tries < (n + 40).max(n) {
                let nm = &names[self.between(0, n - 1) as usize];
                if !l4c.contains(nm) {
                    got += 1;
                    l4c.push(nm.clone());
                }
                tries += 1;
            }
        }
        let (mut ld8, mut l6c, mut la8, mut l30, mut lec) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let m738 = self.m738;
        // The weapons (0x4725b4): type-0 parts with +0x424.
        let weapons: Vec<&Part> = d.parts[WEAPONS]
            .iter()
            .filter(|p| p.n(0x424) != 0)
            .collect();
        for &w in &weapons {
            if w.n(0x420) != 0 {
                continue;
            }
            let name = w.name();
            if self.wp.chosen.iter().any(|c| c == name) {
                continue;
            }
            let cost = self.wp_cost(name);
            if cost == 0 {
                ld8.push(name.to_owned());
            }
            let mut flag = has(ksa(0x384), name);
            if has(sa3e8, name) {
                flag = true;
            }
            if !sa4b8.is_empty() {
                if m738 <= 1 {
                    if !has(sa4b8, name) {
                        continue;
                    }
                    flag = true;
                } else if has(sa4b8, name) {
                    flag = true;
                }
            }
            if !sa3fc.is_empty() {
                if !has(sa3fc, name) && !self.kit_missile(w) {
                    continue;
                }
                flag = true;
            }
            if !sa4e0.is_empty() {
                if !has(sa4e0, name) {
                    continue;
                }
                flag = true;
            }
            if m738 <= 1
                && kflag(0x508)
                && (w.n(0x3bc) != 0 || w.n(0x410) != 0 || w.n(0x414) != 0 || w.n(0x418) != 0)
            {
                continue;
            }
            if !self.any_class_allows(name) {
                continue;
            }
            if self.excluded_weapon(w) {
                continue;
            }
            if self.usable_0x43d7bc(w) != 0 {
                continue;
            }
            if self.usable_0x4400fa(w) != 0 {
                continue;
            }
            if m738 == 1 && has(ksa(0xbc), name) {
                continue;
            }
            if cost >= 999 {
                continue;
            }
            if kflag(0x444) && self.common_weapon(name) {
                flag = true;
            }
            if l4c.iter().any(|x| x == name) {
                lec.push(name.to_owned());
            } else if cost == 0 {
                l6c.push(name.to_owned());
            } else if flag {
                la8.push(name.to_owned());
            } else {
                if !self.common_weapon(name) {
                    continue;
                }
                if has(ksa(0xd0), name) {
                    continue;
                }
                l30.push(name.to_owned());
            }
        }
        self.wp.last_weapon = weapons.last().map(|w| w.name().to_owned());
        self.wp_pick(&ld8, true);
        self.wp_pick(&l4c, true);
        self.wp_take_all(&l4c);
        self.wp_take_all(&ld8);
        if self.wp.m7c4 > 0 {
            let list = ksa(0x53c);
            let nm = list[self.between(0, list.len() as i32 - 1) as usize].clone();
            self.wp_pick(&[nm], true);
        }
        self.wp_pick(&la8, false);
        if !kflag(0x76) || m738 > 1 {
            self.wp_pick(&l30, false);
        }
        if self.wp.m790 {
            let club = self.d.program.club_choices.get(4).cloned();
            self.wp.chosen.extend(club);
        }
        self.wp.d8 = ld8;
        self.wp.l4c = l4c;
        self.wp.l6c = l6c;
        self.wp.la8 = la8;
        self.wp.l30 = l30;
        self.wp.lec = lec;
        self.weapon_list = self.wp.chosen.clone();
        self.weapon_spec = self.wp.spec.clone();
    }

    /// 0x4d9c23: every name not chosen yet, while its cost fits.
    fn wp_take_all(&mut self, list: &[String]) {
        if list.is_empty() {
            return;
        }
        self.wp.m7c8 = false;
        for name in list {
            if self.wp.chosen.contains(name) {
                continue;
            }
            let cost = self.wp_cost(name);
            let Some(w) = self.d.find_in(WEAPONS, name) else {
                continue;
            };
            if cost <= self.wp.slots {
                self.wp.chosen.push(name.clone());
                self.wp.slots -= cost;
                if w.n(0x3bc) != 0 {
                    self.wp.m7cc += 1;
                }
                if w.n(0x3b8) != 0 {
                    self.wp.m7d0 += 1;
                }
                if self.wp.m790 && self.is_club(name) {
                    self.wp.m790 = false;
                }
            }
        }
    }

    /// 0x4d8278(list, p1): up to 40 tries while slots remain.
    fn wp_pick(&mut self, list: &[String], p1: bool) {
        let n = list.len() as i32;
        if n == 0 {
            return;
        }
        let kit = self.kit();
        let ksa = |o: u32| kit.map_or(&[][..], |k| k.sa(o));
        let kflag = |o: u32| kit.is_some_and(|k| k.flag(o));
        let has = |l: &[String], n: &str| l.iter().any(|x| x == n);
        let l50 = ksa(0x410).len();
        let lac = ksa(0x4f4).len();
        let b438 = kflag(0x438);
        let sa424 = ksa(0x424);
        let i43c = (kit.map_or(0, |k| k.i(0x43c))).min(sa424.len() as i32);
        let la4 = ksa(0x3e8).len();
        let (b538, b521, b520) = (kflag(0x538), kflag(0x521), kflag(0x520));
        let (mut cnt3bc, mut cnt3b8) = (0, 0);
        self.wp.m2224 = 0;
        let spec_ok = self.can_specialize()
            && self.classes[0].flag(0x2797)
            && (self.classes.len() == 1 || kit.is_some_and(|k| k.i(0x51c) != 0));
        let mut tries = 0;
        while self.wp.slots >= 1 && tries < 40 {
            tries += 1;
            let mut name = list[(self.between(1, n) - 1) as usize].clone();
            if self.wp.m790 && !self.is_club(&name) && tries < 8 {
                // 0x4d81ad: one of eight club-like weapons, taken when it
                // is in the list.
                let d = self.d;
                let choices = &d.program.club_choices;
                if !choices.is_empty() {
                    let alt = &choices[self.modn(choices.len() as i32) as usize];
                    if list.iter().any(|x| x == alt) {
                        name = alt.clone();
                    }
                }
            }
            if self.wp.m7c8 {
                if lac > 0 {
                    let l = ksa(0x4f4);
                    name = l[self.between(0, l.len() as i32 - 1) as usize].clone();
                } else if l50 > 0 {
                    let l = ksa(0x410);
                    name = l[self.between(0, l.len() as i32 - 1) as usize].clone();
                }
            }
            if self.wp.chosen.contains(&name) {
                continue;
            }
            // 0x4d6c6c: while the kit's sword list (+0x398) is pending, a
            // sword must come from it.
            if self.wp.m78c > 0 && self.is_sword(&name) && !has(ksa(0x398), &name) {
                continue;
            }
            let Some(w) = self.d.find_in(WEAPONS, &name) else {
                if n < 2 {
                    tries = 40;
                }
                continue;
            };
            if b438 && w.n(0x3bc) == 0 && cnt3b8 > cnt3bc {
                continue;
            }
            let cost = self.wp_cost(&name);
            if cost < 0 {
                continue;
            }
            if cost > self.wp.slots {
                if n < 2 {
                    tries = 40;
                }
                continue;
            }
            if i43c != 0 {
                if !has(sa424, &name) {
                    if self.wp.m7d4 < i43c {
                        continue;
                    }
                } else {
                    self.wp.m7d4 += 1;
                }
            }
            if lac > 0 || l50 > 0 {
                if (lac > 0 && has(ksa(0x4f4), &name)) || (l50 > 0 && has(ksa(0x410), &name)) {
                    self.wp.m794 += 1;
                    self.wp.m7c8 = false;
                } else {
                    self.wp.m7c8 = !((lac > 0 && lac as i32 <= self.wp.m794)
                        || (l50 > 0 && l50 as i32 <= self.wp.m794));
                }
            }
            self.wp.chosen.push(name.clone());
            if self.wp.m790 && self.is_club(&name) {
                self.wp.m790 = false;
            }
            if self.wp.m78c > 0 && self.is_sword(&name) {
                self.wp.m78c = 0;
            }
            if self.wp.s788.is_empty() && kflag(0x4ac) {
                // The kit's weapon of choice (+0x788): the first weapon taken
                // that passes +0x4ad (+0x3b8), +0x4ae (+0x3bc) and +0x4af
                // (+0x3bc set, +0x3c0 clear).
                let fails = (kflag(0x4ad) && w.n(0x3b8) == 0)
                    || (kflag(0x4ae) && w.n(0x3bc) == 0)
                    || (kflag(0x4af) && (w.n(0x3bc) == 0 || w.n(0x3c0) != 0));
                if !fails {
                    self.wp.s788 = name.clone();
                }
            }
            if w.n(0x3bc) != 0 {
                cnt3bc += 1;
            }
            if w.n(0x3b8) != 0 {
                cnt3b8 += 1;
            }
            self.wp.slots -= cost;
            self.wp.m2224 += cost;
            if spec_ok && !self.wp.m7c0 {
                let mut ok = true;
                if la4 > 0 {
                    if !has(ksa(0x3e8), &name) {
                        ok = false;
                    }
                    if p1 && !self.common_weapon(&name) {
                        ok = false;
                    }
                }
                if b538 && w.n(0x3b8) != 0 {
                    ok = false;
                }
                if b521 && w.n(0x3bc) == 0 {
                    ok = false;
                }
                if b520 && w.n(0x3b8) == 0 {
                    ok = false;
                }
                let sc = if self.core {
                    self.spec_cost_core(&name)
                } else {
                    self.spec_cost_po()
                };
                if !ok || self.wp.slots < sc || sc == -1 {
                    self.wp.plain.push(name);
                } else {
                    self.wp.m7c0 = true;
                    self.wp.spec.push(name);
                    if self.wp.m7c4 > 0 && sc == 0 {
                        self.wp.m7c4 = 0;
                    }
                    self.wp.slots -= sc;
                    self.wp.m2224 += sc;
                }
            } else {
                self.wp.plain.push(name);
            }
            if n < 2 {
                tries = 40;
            }
        }
    }

    // ---- languages ----

    /// 0x4c3f4d: the racial languages, then 0x4c44ba.
    pub fn st_lang2(&mut self) {
        let sub = self.subrace;
        let sn = sub.name.as_str();
        self.languages.clear();
        // The +0x768 / +0x754 lists are filled only by 0x4d5a07, which
        // returns at once in Core Rules: a Stout or Hairfoot halfling gets
        // no racial language here. In Player's Option they hold the
        // languages naming Halfling, Dwarf or Human (+0x768) or Halfling,
        // Elf or Human (+0x754); a Stout halfling draws 6, a Hairfoot 4.
        let stout = sn.contains(self.t(STOUT_HALFLING));
        if stout || sn.contains(self.t(HAIRFOOT_HALFLING)) {
            if !self.core {
                let keys = if stout {
                    [HALFLING_COMMA, DWARF_COMMA, HUMAN_COMMA]
                } else {
                    [HALFLING_COMMA, ELF_COMMA, HUMAN_COMMA]
                };
                let d = self.d;
                let list: Vec<&str> = d.parts[LANGUAGES]
                    .iter()
                    .map(|p| p.name())
                    .filter(|n| keys.iter().any(|&k| n.contains(self.t(k))))
                    .collect();
                let want = if stout { 6 } else { 4 };
                let mut got = 0;
                while got < want && !list.is_empty() {
                    let n = list[self.between(0, list.len() as i32 - 1) as usize];
                    if !self.languages.iter().any(|l| l == n) {
                        self.languages.push(n.to_owned());
                        got += 1;
                    }
                }
            }
        } else {
            self.languages.extend(sub.languages.iter().cloned());
        }
        if self.d.is(
            sn,
            &[HUMAN, HALF_ORC, HALF_OGRE, HALF_ELF, STANDARD_HALF_ELF],
        ) && !self
            .languages
            .iter()
            .any(|l| l == self.t(HUMAN_REGIONAL_DIALECT))
        {
            self.languages.push(self.t(HUMAN_REGIONAL_DIALECT).into());
        }
        self.lang_nwp();
    }

    /// 0x4d411a: in Player's Option, each known proficiency named `name`
    /// learns the first of ten drawn languages it does not teach yet.
    fn nwp_kit_language(&mut self, name: &str) {
        let pool: Vec<&str> = self.d.parts[LANGUAGES].iter().map(|p| p.name()).collect();
        for i in 0..self.nwp.len() {
            if self.nwp[i].0 != name {
                continue;
            }
            let mut list = self.nwp_langs.remove(&i).unwrap_or_default();
            for _ in 0..10 {
                let k = self.between(0, pool.len() as i32 - 1) as usize;
                let Some(&lang) = pool.get(k) else {
                    break;
                };
                if !lang.is_empty() && !list.iter().any(|l| l == lang) {
                    list.push(lang.to_owned());
                    break;
                }
            }
            self.nwp_langs.insert(i, list);
        }
    }

    /// 0x4c44ba: the languages of each language-teaching proficiency.
    fn lang_nwp(&mut self) {
        let d = self.d;
        let per = if self.kit().is_some_and(|k| k.flag(0x5d6)) {
            2
        } else {
            1
        };
        let pool: Vec<&str> = d.parts[LANGUAGES].iter().map(|p| p.name()).collect();
        if pool.is_empty() {
            return;
        }
        let mut common_done = false;
        for i in 0..self.nwp.len() {
            let name = self.nwp[i].0.clone();
            let Some(p) = d.find_in(NONWEAPON, &name) else {
                continue;
            };
            if p.n(0x75c) == 0 {
                continue;
            }
            let mut list = self.nwp_langs.remove(&i).unwrap_or_default();
            for _ in 0..per {
                let mut got = None;
                if !common_done
                    && name == self.t(MODERN_LANGUAGES)
                    && !list.iter().any(|l| l == self.t(COMMON))
                {
                    got = Some(self.t(COMMON).to_owned());
                    common_done = true;
                }
                while got.is_none() {
                    if pool.iter().all(|p| list.iter().any(|l| l == p)) {
                        break;
                    }
                    let k = self.between(0, pool.len() as i32 - 1) as usize;
                    if !list.iter().any(|l| l == pool[k]) {
                        got = Some(pool[k].to_owned());
                    }
                }
                if let Some(g) = got {
                    list.push(g);
                }
            }
            self.nwp_langs.insert(i, list);
        }
    }
}

/// 0x4b2aab: the single name, or "Select N from a, b and c".
fn kit_option_label(count: i32, names: &[String]) -> String {
    if count == 1 && names.len() == 1 {
        return names[0].clone();
    }
    let mut s = format!("Select {count} from ");
    for (i, n) in names.iter().enumerate() {
        if i > 0 {
            s += ", ";
        }
        if i + 1 == names.len() && i > 0 {
            s.truncate(s.len() - 2);
            s += " and ";
        }
        s += n;
    }
    s
}
