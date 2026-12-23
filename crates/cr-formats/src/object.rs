//! Polymorphic objects: what `CArchive::WriteObject` stores in a `CObList`
//! or `CObArray`, a class tag followed by the object's fields.

use crate::field::Field;
use crate::{ArchiveReader, ArchiveWriter, ClassInfo, Error, ObjectTag, Result};

macro_rules! objects {
    ($( $(#[$meta:meta])* $variant:ident($ty:ty) = $class:literal, $schema:literal; )*) => {
        /// An object of any class this crate can read.
        #[derive(Debug, Clone, PartialEq)]
        pub enum Object {
            $( $(#[$meta])* $variant($ty), )*
        }

        impl Object {
            /// The MFC class name and schema written in the class tag.
            pub fn class(&self) -> (&'static str, u16) {
                match self {
                    $( Self::$variant(_) => ($class, $schema), )*
                }
            }

            fn read_body(class: &ClassInfo, r: &mut ArchiveReader) -> Result<Self> {
                match class.name.as_str() {
                    $( $class => Ok(Self::$variant(<$ty as Field>::read(r)?)), )*
                    _ => Err(Error::UnknownClass(class.name.clone())),
                }
            }

            fn write_body(&self, w: &mut ArchiveWriter) -> Result<()> {
                match self {
                    $( Self::$variant(v) => v.write(w), )*
                }
            }
        }
    };
}

objects! {
    /// `CStringArray` stored as an object.
    StringArray(Vec<String>) = "CStringArray", 0;
    Race(Box<crate::race::Race>) = "CRaceOb", 88;
    MultiClass(crate::race::MultiClass) = "CClassMultiClassOb", 94;
    Class(Box<crate::classes::Class>) = "CClassOb", 88;
    KitBonus(crate::classes::KitBonus) = "CPartKitBonusOb", 1;
    ClassFreeSpells(crate::classes::ClassFreeSpells) = "CClassFreeSpellsOb", 96;
    SpellPoints(crate::classes::SpellPoints) = "CSpellPointsOb", 94;
    InventoryBundle(crate::inventory::InventoryBundle) = "CInventoryBundle", 1;
    Part(Box<crate::parts::Part>) = "CPart", 93;
    PartId(crate::parts::PartId) = "CPartIDOb", 94;
    PartKit(Box<crate::parts::PartKit>) = "CPartKitOb", 1;
    PartKitLevel(crate::parts::PartKitLevel) = "CPartKitLevelOb", 1;
    NumList(crate::parts::NumList) = "CNumList", 1;
    Spell(Box<crate::spells::Spell>) = "CSpellsOb", 88;
    ClassesAllowed(crate::allowed::ClassesAllowed) = "CClassesAllowedOb", 95;
    ClassesAllowedHelper(Box<crate::allowed::ClassesAllowedHelper>) = "CClassesAllowedHelperOb", 95;
    TreasureTable(crate::treasure::TreasureTable) = "CTreasureSingleTableOb", 1;
    TreasureTableEntry(Box<crate::treasure::TreasureTableEntry>) = "CTreasureTableEntry", 1;
    Treasure(crate::treasure::Treasure) = "CTreasureOb", 95;
    PsionicPower(Box<crate::psionic::PsionicPower>) = "CPsionicPowerOb", 96;
    Trap(Box<crate::traps::Trap>) = "CTrapOb", 95;
    PhraseSpacing(Box<crate::phrase::PhraseSpacing>) = "CPhraseSpacingOb", 88;
    Monster(Box<crate::monster::Monster>) = "CMonsterOb", 88;
    MonsterAttack(Box<crate::monster::MonsterAttack>) = "CMonsterAttackOb", 88;
    MonsterType(Box<crate::monster::MonsterType>) = "CMonsterTypeOb", 95;
    EncounterTemplate(Box<crate::encounter::EncounterTemplate>) = "CEncTemplateOb", 88;
    TemplateMonsterProperties(Box<crate::encounter::TemplateMonsterProperties>) = "CEncTemplateMonsterPropertiesOb", 88;
    TemplateNpcProperties(Box<crate::encounter::TemplateNpcProperties>) = "CEncTemplateNPCPropertiesOb", 88;
    TemplateItemProperties(Box<crate::encounter::TemplateItemProperties>) = "CEncTemplateItemPropertiesOb", 88;
    TemplateNumAppear(Box<crate::encounter::TemplateNumAppear>) = "CEncTemplateNumAppearOb", 88;
    EncounterNpc(Box<crate::encounter::EncounterNpc>) = "CEncounterNPCOb", 95;
    Encounter(Box<crate::encounter::Encounter>) = "CEncounterOb", 88;
    MonsterPackage(Box<crate::encounter::MonsterPackage>) = "CEncounterMonsterPackageOb", 88;
    MonsterHp(crate::encounter::MonsterHp) = "CEncounterMonHpOb", 88;
    NpcPackage(Box<crate::encounter::NpcPackage>) = "CEncounterNPCPackageOb", 88;
    FrequencyTable(Box<crate::encounter::FrequencyTable>) = "CEncounterFreqTableOb", 1;
}

impl Object {
    fn read_new(class: ClassInfo, r: &mut ArchiveReader) -> Result<Self> {
        r.enter()?;
        let object = Self::read_body(&class, r);
        r.leave();
        let object = object?;
        let (_, schema) = object.class();
        if class.schema != schema {
            return Err(Error::UnexpectedSchema {
                class: class.name,
                expected: schema,
                found: class.schema,
            });
        }
        Ok(object)
    }
}

impl Field for Object {
    fn read(r: &mut ArchiveReader) -> Result<Self> {
        let offset = r.position();
        match r.read_object_tag()? {
            ObjectTag::New(class) => Self::read_new(class, r),
            tag => Err(Error::UnexpectedTag { offset, tag }),
        }
    }

    fn write(&self, w: &mut ArchiveWriter) -> Result<()> {
        let (name, schema) = self.class();
        w.write_object_tag(&ClassInfo {
            name: name.into(),
            schema,
        });
        self.write_body(w)
    }
}

/// A pointer member that may be `NULL`.
impl Field for Option<Box<Object>> {
    fn read(r: &mut ArchiveReader) -> Result<Self> {
        let offset = r.position();
        match r.read_object_tag()? {
            ObjectTag::Null => Ok(None),
            ObjectTag::New(class) => Object::read_new(class, r).map(|o| Some(Box::new(o))),
            tag => Err(Error::UnexpectedTag { offset, tag }),
        }
    }

    fn write(&self, w: &mut ArchiveWriter) -> Result<()> {
        match self {
            None => {
                w.write_null_object();
                Ok(())
            }
            Some(object) => object.write(w),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `CInventoryBundle` holding one item whose contents are another
    /// bundle, `levels` deep: the self-recursive edge of the format.
    fn nested_bundles(levels: usize) -> Vec<u8> {
        let mut data = vec![0xFF, 0xFF, 0x01, 0x00, 0x10, 0x00];
        data.extend_from_slice(b"CInventoryBundle");
        for _ in 0..levels {
            // One item: empty name, quantity 0, then a class-ref tag for
            // the bundle class (slot 1) that opens the next level.
            data.extend_from_slice(&[0x01, 0x00, 0x00, 0, 0, 0, 0, 0x01, 0x80]);
        }
        data.extend_from_slice(&[0x00, 0x00]); // the innermost bundle is empty
        for _ in 0..levels {
            data.extend_from_slice(&[0, 0, 0, 0, 0, 0]); // unknown_0x8, flag, no extra
        }
        data
    }

    #[test]
    fn bundles_nest_as_deep_as_the_original_needs() {
        let data = nested_bundles(8);
        let mut r = ArchiveReader::new(&data);
        let object = Object::read(&mut r).expect("eight levels read");
        assert!(matches!(object, Object::InventoryBundle(_)));
        r.finish().expect("nothing left over");
    }

    #[test]
    // PL-017: the first finding of the audit of 2026-12-23.
    fn nesting_past_the_limit_is_an_error_not_a_stack_overflow() {
        // Deep enough to overflow a small stack if the reader recursed
        // without a bound; run on such a stack so the test itself proves it.
        let data = nested_bundles(200_000);
        let result = std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(move || {
                let mut r = ArchiveReader::new(&data);
                Object::read(&mut r).map(|_| ())
            })
            .expect("thread")
            .join()
            .expect("the reader must not overflow the stack");
        let message = result.expect_err("too deep").to_string();
        assert!(message.contains("nested deeper than"), "{message}");
    }
}
