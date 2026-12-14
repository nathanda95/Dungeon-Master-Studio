//! Fondations privées des fiches. Les valeurs absentes restent facultatives.
use crate::contracts::{self, Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const RULESET_ID: &str = "1e5d7a11-38bc-4326-86f3-06617a04b919";

#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Ability {
    Strength,
    Dexterity,
    Constitution,
    Intelligence,
    Wisdom,
    Charisma,
}

#[derive(PartialOrd, Ord, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Skill {
    Athletics,
    Acrobatics,
    SleightOfHand,
    Stealth,
    Arcana,
    History,
    Investigation,
    Nature,
    Religion,
    AnimalHandling,
    Insight,
    Medicine,
    Perception,
    Survival,
    Intimidation,
    Persuasion,
    Performance,
    Deception,
}

#[derive(PartialOrd, Ord, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum Movement {
    Fly,
    Swim,
    Climb,
    Burrow,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Training {
    None,
    Half,
    Proficient,
    Expertise,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Check {
    pub(crate) training: Option<Training>,
    pub(crate) adjustment: Option<i16>,
    pub(crate) explicit_bonus: Option<i16>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Attack {
    name: String,
    ability: Option<Ability>,
    explicit_bonus: Option<i16>,
    damage: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Feature {
    name: String,
    description: String,
    category: Option<String>,
    resource: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Resource {
    name: String,
    maximum: Option<u16>,
    remaining: Option<u16>,
    recovery: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Casting {
    name: String,
    ability: Option<Ability>,
    save_dc: Option<u16>,
    attack_bonus: Option<i16>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ClassLevel {
    name: String,
    subclass: Option<String>,
    level: u8,
    hit_die: Option<u8>,
    hit_dice_used: Option<u8>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Identity {
    player: String,
    species: String,
    heritage: String,
    background: String,
    alignment: String,
    size: String,
    age: String,
    appearance: String,
    personality: String,
    motivations: String,
    relations: String,
    story: String,
    experience: Option<u32>,
    classes: Vec<ClassLevel>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Creature {
    category: String,
    challenge: String,
    hp_formula: String,
    movement_notes: String,
    experience: Option<u32>,
    tactics: String,
    treasure: String,
    habitat: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Vitality {
    temp_hp: Option<u32>,
    death_successes: Option<u8>,
    death_failures: Option<u8>,
    heroic_inspiration: Option<bool>,
    exhaustion: Option<u8>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Item {
    name: String,
    category: String,
    quantity: u32,
    weight_kg: Option<f64>,
    price: Option<String>,
    equipped: bool,
    attuned: bool,
    description: String,
    source: Option<String>,
    source_entry_id: Option<uuid::Uuid>,
    rarity: Option<String>,
    properties: Option<String>,
    mastery: Option<String>,
    attunement: Option<String>,
    damage: Option<String>,
    armor_class: Option<String>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Money {
    copper: u32,
    silver: u32,
    electrum: u32,
    gold: u32,
    platinum: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Spell {
    name: String,
    level: Option<u8>,
    school: String,
    casting_time: String,
    range: String,
    components: String,
    duration: String,
    concentration: bool,
    ritual: bool,
    state: String,
    description: String,
    source: Option<String>,
    source_entry_id: Option<uuid::Uuid>,
    classes: Option<String>,
    saving_throws: Option<String>,
    effect_types: Option<String>,
    scaling: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Slot {
    kind: SlotKind,
    level: u8,
    maximum: u8,
    used: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum SlotKind {
    Standard,
    Pact,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    #[serde(default)]
    abilities: BTreeMap<Ability, u8>,
    #[serde(default)]
    pub(crate) skills: BTreeMap<Skill, Check>,
    #[serde(default)]
    pub(crate) saves: BTreeMap<Ability, Check>,
    #[serde(default)]
    proficiencies: Vec<String>,
    #[serde(default)]
    movement_m: BTreeMap<Movement, f64>,
    #[serde(default)]
    attacks: Vec<Attack>,
    #[serde(default)]
    features: Vec<Feature>,
    #[serde(default)]
    resources: Vec<Resource>,
    #[serde(default)]
    casting: Vec<Casting>,
    #[serde(default)]
    resistances: Vec<String>,
    #[serde(default)]
    vulnerabilities: Vec<String>,
    #[serde(default)]
    immunities: Vec<String>,
    #[serde(default)]
    condition_immunities: Vec<String>,
    #[serde(default)]
    senses: Vec<String>,
    #[serde(default)]
    languages: Vec<String>,
    armor_method: Option<String>,
    initiative_override: Option<i16>,
    proficiency_override: Option<u8>,
    identity: Option<Identity>,
    creature: Option<Creature>,
    vitality: Option<Vitality>,
    money: Option<Money>,
    #[serde(default)]
    inventory: Vec<Item>,
    #[serde(default)]
    spells: Vec<Spell>,
    #[serde(default)]
    slots: Vec<Slot>,
}

impl Profile {
    pub fn validate(&self) -> Result<()> {
        if self
            .abilities
            .values()
            .any(|score| !(1..=30).contains(score))
            || self
                .movement_m
                .values()
                .any(|speed| !(0.0..=100_000.0).contains(speed))
            || self
                .proficiency_override
                .is_some_and(|bonus| !(1..=9).contains(&bonus))
        {
            return Err(Error::invalid(
                "Caractéristique, déplacement additionnel ou maîtrise invalide.",
            ));
        }
        if let Some(identity) = &self.identity {
            for field in [
                &identity.player,
                &identity.species,
                &identity.heritage,
                &identity.background,
                &identity.alignment,
                &identity.size,
                &identity.age,
            ] {
                contracts::text(field, 120, false)?;
            }
            for field in [
                &identity.appearance,
                &identity.personality,
                &identity.motivations,
                &identity.relations,
                &identity.story,
            ] {
                contracts::text(field, 4000, false)?;
            }
            if identity.classes.len() > 20
                || identity
                    .classes
                    .iter()
                    .map(|class| u32::from(class.level))
                    .sum::<u32>()
                    > 20
            {
                return Err(Error::invalid(
                    "Le total des niveaux doit rester dans la plage 1–20.",
                ));
            }
            for class in &identity.classes {
                contracts::text(&class.name, 120, true)?;
                if let Some(subclass) = &class.subclass {
                    contracts::text(subclass, 120, true)?;
                }
                if class.level == 0
                    || class
                        .hit_die
                        .is_some_and(|die| !matches!(die, 6 | 8 | 10 | 12))
                    || class.hit_dice_used.is_some_and(|used| used > class.level)
                {
                    return Err(Error::invalid("Niveau ou dés de vie invalides."));
                }
            }
        }
        if let Some(creature) = &self.creature {
            for field in [
                &creature.category,
                &creature.challenge,
                &creature.hp_formula,
            ] {
                contracts::text(field, 120, false)?;
            }
            for field in [&creature.tactics, &creature.treasure, &creature.habitat] {
                contracts::text(field, 4000, false)?;
            }
        }
        if self.vitality.as_ref().is_some_and(|v| {
            v.exhaustion.is_some_and(|x| x > 6)
                || [v.death_successes, v.death_failures]
                    .into_iter()
                    .flatten()
                    .any(|x| x > 3)
        }) {
            return Err(Error::invalid(
                "Épuisement ou sauvegardes contre la mort hors limites.",
            ));
        }
        bounded(&self.inventory)?;
        for item in &self.inventory {
            contracts::text(&item.name, 120, true)?;
            contracts::text(&item.category, 120, false)?;
            let description_limit = if item.source_entry_id.is_some() {
                12_000
            } else {
                4_000
            };
            contracts::text(&item.description, description_limit, false)?;
            if let Some(price) = &item.price {
                contracts::text(price, 120, false)?;
            }
            for value in [
                &item.source,
                &item.rarity,
                &item.properties,
                &item.mastery,
                &item.attunement,
                &item.damage,
                &item.armor_class,
            ]
            .into_iter()
            .flatten()
            {
                contracts::text(value, 500, false)?;
            }
            if item.quantity == 0
                || item
                    .weight_kg
                    .is_some_and(|weight| !(0.0..=100_000.0).contains(&weight))
            {
                return Err(Error::invalid("Quantité ou poids invalide."));
            }
        }
        if self.inventory.iter().filter(|item| item.attuned).count() > 3 {
            return Err(Error::invalid("Trois objets harmonisés au maximum."));
        }
        bounded(&self.spells)?;
        for spell in &self.spells {
            contracts::text(&spell.name, 120, true)?;
            for field in [
                &spell.school,
                &spell.casting_time,
                &spell.range,
                &spell.components,
                &spell.duration,
                &spell.state,
            ] {
                contracts::text(field, 500, false)?;
            }
            contracts::text(&spell.description, 12000, false)?;
            if let Some(source) = &spell.source {
                contracts::text(source, 500, false)?;
            }
            for value in [&spell.classes, &spell.saving_throws, &spell.effect_types]
                .into_iter()
                .flatten()
            {
                contracts::text(value, 500, false)?;
            }
            if let Some(scaling) = &spell.scaling {
                contracts::text(scaling, 4000, false)?;
            }
            if spell.level.is_some_and(|level| level > 9) {
                return Err(Error::invalid("Niveau de sort invalide."));
            }
        }
        bounded(&self.slots)?;
        let mut slots = HashSet::new();
        for slot in &self.slots {
            if !(1..=9).contains(&slot.level)
                || slot.used > slot.maximum
                || !slots.insert((slot.kind, slot.level))
            {
                return Err(Error::invalid(
                    "Niveau, consommation ou doublon d’emplacement invalide.",
                ));
            }
        }
        for values in [
            &self.proficiencies,
            &self.resistances,
            &self.vulnerabilities,
            &self.immunities,
            &self.condition_immunities,
            &self.senses,
            &self.languages,
        ] {
            bounded(values)?;
            for value in values {
                contracts::text(value, 120, true)?;
            }
        }
        if let Some(method) = &self.armor_method {
            contracts::text(method, 500, true)?;
        }
        bounded(&self.attacks)?;
        for attack in &self.attacks {
            contracts::text(&attack.name, 120, true)?;
            if let Some(damage) = &attack.damage {
                contracts::text(damage, 500, true)?;
            }
        }
        bounded(&self.resources)?;
        let mut resources = HashSet::new();
        for resource in &self.resources {
            contracts::text(&resource.name, 120, true)?;
            if resource
                .remaining
                .zip(resource.maximum)
                .is_some_and(|(remaining, max)| remaining > max)
            {
                return Err(Error::invalid(
                    "Le nombre d’usages restants dépasse le maximum.",
                ));
            }
            if !resources.insert(resource.name.as_str()) {
                return Err(Error::invalid("Nom de ressource dupliqué."));
            }
            if let Some(recovery) = &resource.recovery {
                contracts::text(recovery, 500, true)?;
            }
        }
        bounded(&self.features)?;
        for feature in &self.features {
            contracts::text(&feature.name, 120, true)?;
            contracts::text(&feature.description, 4000, false)?;
            if feature
                .resource
                .as_deref()
                .is_some_and(|name| !resources.contains(name))
            {
                return Err(Error::invalid("Ressource de capacité inconnue."));
            }
        }
        bounded(&self.casting)?;
        for casting in &self.casting {
            contracts::text(&casting.name, 120, true)?;
        }
        Ok(())
    }

    pub fn spend_hit_dice(&mut self, rolls: BTreeMap<String, Vec<u8>>) -> Result<i32> {
        if rolls.is_empty() {
            return Ok(0);
        }
        let constitution = self
            .abilities
            .get(&Ability::Constitution)
            .and_then(|&score| ability_modifier(score))
            .ok_or_else(|| {
                Error::invalid("Renseignez la Constitution avant de dépenser des dés de vie.")
            })?;
        let identity = self
            .identity
            .as_mut()
            .ok_or_else(|| Error::invalid("Aucune classe renseignée."))?;
        let mut healing = 0_i32;
        for (name, faces) in rolls {
            let class = identity
                .classes
                .iter_mut()
                .find(|class| class.name == name)
                .ok_or_else(|| Error::invalid("Classe inconnue pour ces dés de vie."))?;
            let die = class
                .hit_die
                .ok_or_else(|| Error::invalid("Type de dé de vie non renseigné."))?;
            let used = class
                .hit_dice_used
                .ok_or_else(|| Error::invalid("Nombre de dés déjà dépensés non renseigné."))?;
            if faces.len() > usize::from(class.level - used)
                || faces.iter().any(|face| !(1..=die).contains(face))
            {
                return Err(Error::invalid("Résultat ou nombre de dés de vie invalide."));
            }
            class.hit_dice_used = Some(used + faces.len() as u8);
            healing += faces
                .into_iter()
                .map(|face| (i32::from(face) + i32::from(constitution)).max(1))
                .sum::<i32>();
        }
        Ok(healing)
    }

    pub fn initial_temp_hp(&self) -> Option<i32> {
        self.vitality
            .as_ref()?
            .temp_hp
            .and_then(|hp| i32::try_from(hp).ok())
    }

    pub fn set_resource(&mut self, name: &str, remaining: u16) -> Result<()> {
        let resource = self
            .resources
            .iter_mut()
            .find(|resource| resource.name == name)
            .ok_or_else(|| Error::invalid("Ressource de combat inconnue."))?;
        if resource.maximum.is_none_or(|maximum| remaining > maximum) {
            return Err(Error::invalid(
                "Usages restants hors de la limite de cette ressource.",
            ));
        }
        resource.remaining = Some(remaining);
        Ok(())
    }

    pub fn set_slot_used(&mut self, pact: bool, level: u8, used: u8) -> Result<()> {
        let kind = if pact {
            SlotKind::Pact
        } else {
            SlotKind::Standard
        };
        let slot = self
            .slots
            .iter_mut()
            .find(|slot| slot.kind == kind && slot.level == level)
            .ok_or_else(|| Error::invalid("Emplacement absent du profil."))?;
        if used > slot.maximum {
            return Err(Error::invalid(
                "Nombre d’emplacements dépensés hors limites.",
            ));
        }
        slot.used = used;
        Ok(())
    }

    pub fn add_found_item(&mut self, name: String, description: String) -> Result<()> {
        self.inventory.push(Item {
            name,
            category: "Découverte".into(),
            quantity: 1,
            weight_kg: None,
            price: None,
            equipped: false,
            attuned: false,
            description,
            ..Item::default()
        });
        self.validate()
    }

    pub fn derived(&self, level: Option<i32>) -> Derived {
        let level = self
            .identity
            .as_ref()
            .filter(|identity| !identity.classes.is_empty())
            .map(|identity| {
                identity
                    .classes
                    .iter()
                    .map(|class| i32::from(class.level))
                    .sum()
            })
            .or(level);
        let proficiency = self
            .proficiency_override
            .or_else(|| level.and_then(proficiency_by_level));
        let modifier = |ability| {
            self.abilities
                .get(&ability)
                .copied()
                .and_then(ability_modifier)
                .map(i16::from)
        };
        let perception = self.skills.get(&Skill::Perception);
        let passive_perception = perception
            .and_then(|check| check.explicit_bonus)
            .or_else(|| {
                let modifier = modifier(Ability::Wisdom)?;
                let training = match perception.and_then(|check| check.training) {
                    Some(Training::Half) => i16::from(proficiency?) / 2,
                    Some(Training::Proficient) => i16::from(proficiency?),
                    Some(Training::Expertise) => 2 * i16::from(proficiency?),
                    _ => 0,
                };
                let adjustment = perception
                    .and_then(|check| check.adjustment)
                    .map_or(0, i32::from);
                i16::try_from(i32::from(modifier) + i32::from(training) + adjustment).ok()
            })
            .map(|value| 10 + i32::from(value));
        Derived {
            modifiers: self
                .abilities
                .iter()
                .filter_map(|(&ability, &score)| {
                    ability_modifier(score).map(|modifier| (ability, modifier))
                })
                .collect(),
            initiative: self
                .initiative_override
                .or_else(|| modifier(Ability::Dexterity)),
            passive_perception,
            money_copper: self.money.as_ref().map(|money| {
                u64::from(money.copper)
                    + 10 * u64::from(money.silver)
                    + 50 * u64::from(money.electrum)
                    + 100 * u64::from(money.gold)
                    + 1000 * u64::from(money.platinum)
            }),
            inventory_weight_kg: (!self.inventory.is_empty()
                && self.inventory.iter().all(|item| item.weight_kg.is_some()))
            .then(|| {
                self.inventory
                    .iter()
                    .map(|item| item.weight_kg.unwrap_or_default() * f64::from(item.quantity))
                    .sum()
            }),
            proficiency,
            casting: self
                .casting
                .iter()
                .map(|cast| {
                    let stat = cast
                        .ability
                        .and_then(|ability| self.abilities.get(&ability).copied())
                        .and_then(ability_modifier);
                    let base = proficiency
                        .zip(stat)
                        .map(|(p, s)| i16::from(p) + i16::from(s));
                    let save_dc = cast
                        .save_dc
                        .map(i32::from)
                        .or_else(|| base.map(|value| 8 + i32::from(value)));
                    let attack_bonus = cast.attack_bonus.or(base);
                    CastingDerived {
                        name: cast.name.clone(),
                        save_dc,
                        attack_bonus,
                    }
                })
                .collect(),
            total_level: level.filter(|level| (1..=20).contains(level)),
        }
    }
}

fn bounded<T>(values: &[T]) -> Result<()> {
    if values.len() > 100 {
        return Err(Error::invalid("Liste de fiche trop longue."));
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CastingDerived {
    name: String,
    save_dc: Option<i32>,
    attack_bonus: Option<i16>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Derived {
    pub(crate) modifiers: BTreeMap<Ability, i8>,
    pub(crate) proficiency: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    initiative: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    passive_perception: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    money_copper: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inventory_weight_kg: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    casting: Vec<CastingDerived>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total_level: Option<i32>,
}

fn ability_modifier(score: u8) -> Option<i8> {
    (1..=30)
        .contains(&score)
        .then(|| (score as i8 - 10).div_euclid(2))
}

fn proficiency_by_level(level: i32) -> Option<u8> {
    (1..=20)
        .contains(&level)
        .then(|| (2 + (level - 1) / 4) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_and_total_level_boundaries() {
        for (score, modifier) in [
            (1, -5),
            (3, -4),
            (8, -1),
            (9, -1),
            (10, 0),
            (11, 0),
            (17, 3),
            (20, 5),
            (30, 10),
        ] {
            assert_eq!(ability_modifier(score), Some(modifier));
        }
        for (level, bonus) in [(1, 2), (4, 2), (5, 3), (9, 4), (13, 5), (17, 6), (20, 6)] {
            assert_eq!(proficiency_by_level(level), Some(bonus));
        }
        assert_eq!(ability_modifier(0), None);
        assert_eq!(proficiency_by_level(21), None);
        let empty: Profile = serde_json::from_str("{}").unwrap();
        assert_eq!(
            serde_json::to_value(empty.derived(None)).unwrap(),
            serde_json::json!({"modifiers":{},"proficiency":null})
        );
    }
}

#[derive(Serialize)]
pub struct RestPreview {
    pub profile: Profile,
    pub changes: Vec<String>,
}

pub fn preview_rest(mut profile: Profile, long: bool) -> Result<RestPreview> {
    profile.validate()?;
    let mut changes = Vec::new();
    for resource in &mut profile.resources {
        let recovers = resource.recovery.as_deref() == Some("short")
            || (long && resource.recovery.as_deref() == Some("long"));
        if recovers
            && resource
                .remaining
                .zip(resource.maximum)
                .is_some_and(|(remaining, max)| remaining < max)
        {
            resource.remaining = resource.maximum;
            changes.push(format!("Ressource restaurée · {}", resource.name));
        }
    }
    for slot in &mut profile.slots {
        if slot.used > 0 && (long || slot.kind == SlotKind::Pact) {
            slot.used = 0;
            let name = if slot.kind == SlotKind::Pact {
                "pacte"
            } else {
                "classique"
            };
            changes.push(format!(
                "Emplacements {name} de niveau {} restaurés",
                slot.level
            ));
        }
    }
    if long {
        if let Some(identity) = &mut profile.identity {
            for class in &mut identity.classes {
                if class.hit_dice_used.is_some_and(|used| used > 0) {
                    class.hit_dice_used = Some(0);
                    changes.push(format!("Dés de vie récupérés · {}", class.name));
                }
            }
        }
        if let Some(vitality) = &mut profile.vitality {
            if let Some(exhaustion) = vitality.exhaustion.filter(|n| *n > 0) {
                vitality.exhaustion = Some(exhaustion - 1);
                changes.push("Épuisement réduit d’un niveau".into());
            }
        }
    }
    if changes.is_empty() {
        changes.push("Aucune récupération chiffrée dans le profil.".into());
    }
    Ok(RestPreview { profile, changes })
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    #[test]
    fn spells_and_recovery_keep_pact_and_standard_independent() {
        let profile:Profile=serde_json::from_value(serde_json::json!({
            "abilities":{"charisma":16},"casting":[{"name":"Barde","ability":"charisma"}],
            "resources":[{"name":"Court","maximum":2,"remaining":0,"recovery":"short"},{"name":"Long","maximum":1,"remaining":0,"recovery":"long"}],
            "slots":[{"kind":"standard","level":1,"maximum":2,"used":2},{"kind":"pact","level":1,"maximum":1,"used":1}]
        })).unwrap();
        let stats = profile.derived(Some(3));
        assert_eq!(
            (stats.casting[0].save_dc, stats.casting[0].attack_bonus),
            (Some(13), Some(5))
        );
        let recovered = preview_rest(profile, false).unwrap().profile;
        assert_eq!((recovered.slots[0].used, recovered.slots[1].used), (2, 0));
        assert_eq!(
            (
                recovered.resources[0].remaining,
                recovered.resources[1].remaining
            ),
            (Some(2), Some(0))
        );
        let recovered = preview_rest(recovered, true).unwrap().profile;
        assert_eq!(
            (recovered.slots[0].used, recovered.resources[1].remaining),
            (0, Some(1))
        );
    }
}
