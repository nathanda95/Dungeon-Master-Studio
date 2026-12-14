use crate::{
    contracts::{self, Error, Result},
    dnd2024::RULESET_ID,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use tauri::{State, WebviewWindow};

const DATA: &str = include_str!("../data/srd-fr-5.2.1.json");

pub async fn seed(pool: &SqlitePool) -> Result<()> {
    use sha2::{Digest, Sha256};
    let fingerprint = format!("{:x}", Sha256::digest(DATA.as_bytes()));
    let installed: Option<String> = sqlx::query_scalar(
        "SELECT json_extract(value_json,'$') FROM app_settings WHERE key='srd.fr.5.2.1.index'",
    )
    .fetch_optional(pool)
    .await?;
    let count: i64 = sqlx::query_scalar("SELECT json_array_length(?,'$.entries')")
        .bind(DATA)
        .fetch_one(pool)
        .await?;
    let present: i64 = sqlx::query_scalar("SELECT count(*) FROM rule_entries WHERE ruleset_id=? AND source_reference LIKE 'SRD-FR-521:p.%'")
        .bind(RULESET_ID).fetch_one(pool).await?;
    if present >= count && installed.as_deref() == Some(fingerprint.as_str()) {
        return Ok(());
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query("UPDATE rulesets SET attribution=json_extract(?,'$.attribution') WHERE id=?")
        .bind(DATA)
        .bind(RULESET_ID)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO rule_entries(id,ruleset_id,kind,source_key,name,payload_json,source_reference)
        SELECT json_extract(value,'$.id'),?,json_extract(value,'$.kind'),json_extract(value,'$.key'),
        json_extract(value,'$.name'),value,'SRD-FR-521:p.' || json_extract(value,'$.page')
        FROM json_each(?,'$.entries') WHERE 1
        ON CONFLICT(ruleset_id,kind,source_key) DO UPDATE SET
          name=excluded.name,payload_json=excluded.payload_json,source_reference=excluded.source_reference
        WHERE rule_entries.source_reference LIKE 'SRD-FR-521:p.%' ")
        .bind(RULESET_ID).bind(DATA).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO app_settings(key,value_json,updated_at_ms) VALUES('srd.fr.5.2.1.index',json_quote(?),?)
        ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json,updated_at_ms=excluded.updated_at_ms")
        .bind(fingerprint).bind(contracts::now()).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    id: String,
    name: String,
    kind: String,
    page: i64,
    text: String,
    classification: Option<String>,
    challenge: Option<String>,
    level: Option<i64>,
    school: Option<String>,
    casting_time: Option<String>,
    range: Option<String>,
    components: Option<String>,
    duration: Option<String>,
    concentration: Option<bool>,
    ritual: Option<bool>,
    page_end: Option<u32>,
    total_count: i64,
    #[serde(skip)]
    reading_payload: Option<String>,
    #[sqlx(skip)]
    creature_reading: Option<CreatureReading>,
    #[sqlx(skip)]
    spell_reading: Option<SpellReading>,
    #[sqlx(skip)]
    equipment_reading: Option<EquipmentReading>,
    #[serde(skip)]
    navigation_payload: String,
    #[sqlx(skip)]
    navigation: Option<EntryNavigation>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct EntryNavigation {
    pages: Option<Vec<EntryPage>>,
    relations: Option<Vec<RelatedEntry>>,
    unresolved: Option<Vec<UnresolvedReference>>,
}

#[derive(Deserialize, Serialize)]
struct EntryPage {
    page: u32,
    text: String,
}

#[derive(Deserialize, Serialize)]
struct RelatedEntry {
    id: String,
    name: String,
    label: String,
    page: u32,
    level: Option<u32>,
}

#[derive(Deserialize, Serialize)]
struct UnresolvedReference {
    name: String,
    reason: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct SpellReading {
    classes: Vec<String>,
    saving_throws: Vec<String>,
    effect_types: Vec<String>,
    description: String,
    scaling: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct EquipmentReading {
    category: String,
    price: Option<String>,
    weight_kg: Option<f64>,
    rarity: Option<String>,
    properties: Option<String>,
    mastery: Option<String>,
    attunement: Option<String>,
    damage: Option<String>,
    armor_class: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CreatureReading {
    armor_class: Option<i64>,
    hp_max: Option<i64>,
    speed_m: Option<f64>,
    profile: crate::dnd2024::Profile,
    derived: crate::dnd2024::Derived,
    review: Vec<String>,
}

impl CreatureReading {
    fn from_payload(payload: &str) -> Option<Self> {
        let payload: serde_json::Value = serde_json::from_str(payload).ok()?;
        payload["statBlock"].as_object()?;
        let profile = creature_profile(&payload).ok()?;
        Some(Self {
            armor_class: payload["armorClass"].as_i64(),
            hp_max: payload["hp"].as_i64(),
            speed_m: payload["walkM"].as_f64(),
            derived: profile.derived(None),
            profile,
            review: serde_json::from_value(payload["statBlockReview"].clone()).unwrap_or_default(),
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Search {
    search: String,
    detail: String,
    kind: Option<String>,
    challenge: Option<String>,
    level: Option<i64>,
    offset: u32,
    entry_id: Option<String>,
    #[serde(default)]
    facets: Vec<SearchFacet>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchFacet {
    key: String,
    value: String,
}

fn validated_facets(kind: Option<&str>, facets: &[SearchFacet]) -> Result<String> {
    let mut keys = std::collections::HashSet::new();
    let mut terms = Vec::new();
    for facet in facets {
        let value = contracts::text(&facet.value, 120, true)?;
        if !keys.insert(&facet.key)
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(Error::invalid("Filtres du compendium invalides."));
        }
        let mode = match (kind, facet.key.as_str()) {
            (Some("creature"), "defense" | "trait" | "tags" | "alignment" | "creatureType")
            | (Some("spell"), "castingTime" | "effect")
            | (Some("equipment" | "magicItem"), "category" | "properties" | "mastery") => {
                "contains"
            }
            (Some("creature"), "movement" | "size")
            | (Some("spell"), "classes")
            | (Some("equipment" | "magicItem"), "rarity") => "member",
            (
                Some("creature"),
                "strength" | "dexterity" | "constitution" | "intelligence" | "wisdom" | "charisma",
            )
            | (Some("spell"), "school" | "ritual" | "concentration")
            | (Some("equipment" | "magicItem"), "price" | "attunement") => "exact",
            _ => return Err(Error::invalid("Filtre indisponible pour cette catégorie.")),
        };
        terms.push(serde_json::json!({"key": facet.key, "value": value, "mode": mode}));
    }
    Ok(serde_json::Value::Array(terms).to_string())
}

#[tauri::command]
pub async fn compendium_search(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    query: Search,
) -> Result<Vec<Entry>> {
    contracts::gm(&window)?;
    search_entries(&pool, query).await
}

async fn search_entries(pool: &SqlitePool, query: Search) -> Result<Vec<Entry>> {
    let Search {
        search,
        detail,
        kind,
        challenge,
        level,
        offset,
        entry_id,
        facets,
    } = query;
    let search = contracts::text(&search, 120, false)?;
    let detail = contracts::text(&detail, 120, false)?;
    if offset > 10_000 || level.is_some_and(|n| !(0..=9).contains(&n)) {
        return Err(Error::invalid("Filtres du compendium invalides."));
    }
    if let Some(id) = &entry_id {
        reference_id(id)?;
    }
    let facets = validated_facets(kind.as_deref(), &facets)?;
    let mut entries: Vec<Entry> = sqlx::query_as("SELECT id,name,kind,COUNT(*) OVER() AS total_count,json_extract(payload_json,'$.page') AS page,
        json_extract(payload_json,'$.text') AS text,json_extract(payload_json,'$.classification') AS classification,
        json_extract(payload_json,'$.challenge') AS challenge,json_extract(payload_json,'$.level') AS level,
        json_extract(payload_json,'$.school') AS school,json_extract(payload_json,'$.castingTime') AS casting_time,
        json_extract(payload_json,'$.range') AS range,json_extract(payload_json,'$.components') AS components,
        json_extract(payload_json,'$.duration') AS duration,json_extract(payload_json,'$.concentration') AS concentration,
        json_extract(payload_json,'$.ritual') AS ritual,json_extract(payload_json,'$.pageEnd') AS page_end,
        CASE WHEN kind IN ('creature','spell') THEN payload_json
             WHEN kind IN ('equipment','magicItem') THEN json_extract(payload_json,'$.equipmentReading') END AS reading_payload,
        json_object('pages',json_extract(payload_json,'$.optionPages'),'relations',json_extract(payload_json,'$.relations'),
                    'unresolved',json_extract(payload_json,'$.unresolvedReferences')) AS navigation_payload
        FROM rule_entries WHERE ruleset_id=? AND source_reference LIKE 'SRD-FR-521:p.%'
        AND (? IS NULL OR id=?) AND instr(json_extract(payload_json,'$.search'),?)>0
        AND (?='' OR instr(json_extract(payload_json,'$.searchText'),?)>0) AND (? IS NULL OR kind=?)
        AND NOT EXISTS (
            SELECT 1 FROM json_each(?) AS filter WHERE NOT COALESCE(
                CASE json_extract(filter.value,'$.mode')
                    WHEN 'contains' THEN instr(json_extract(payload_json,'$.facets.' || json_extract(filter.value,'$.key')),
                                               json_extract(filter.value,'$.value')) > 0
                    WHEN 'member' THEN instr(json_extract(payload_json,'$.facets.' || json_extract(filter.value,'$.key')),
                                             '|' || json_extract(filter.value,'$.value') || '|') > 0
                    ELSE json_extract(payload_json,'$.facets.' || json_extract(filter.value,'$.key')) = json_extract(filter.value,'$.value')
                END, 0)
        )
        AND (? IS NULL OR json_extract(payload_json,'$.challenge')=?)
        AND (? IS NULL OR json_extract(payload_json,'$.level')=?)
        ORDER BY name,id LIMIT 30 OFFSET ?")
        .bind(RULESET_ID).bind(&entry_id).bind(&entry_id).bind(search).bind(detail).bind(detail).bind(&kind).bind(&kind).bind(&facets).bind(&challenge).bind(&challenge).bind(level).bind(level).bind(offset)
        .fetch_all(pool).await?;
    for entry in &mut entries {
        entry.navigation = serde_json::from_str(&entry.navigation_payload).ok();
        if let Some(payload) = entry.reading_payload.take() {
            match entry.kind.as_str() {
                "spell" => entry.spell_reading = serde_json::from_str(&payload).ok(),
                "creature" => entry.creature_reading = CreatureReading::from_payload(&payload),
                _ => entry.equipment_reading = serde_json::from_str(&payload).ok(),
            }
        }
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_keeps_page_spans_table_cells_and_corrected_section_boundaries() {
        let catalog: serde_json::Value = serde_json::from_str(DATA).unwrap();
        let entries = catalog["entries"].as_array().unwrap();
        let entry = |key| entries.iter().find(|entry| entry["key"] == key).unwrap();
        for (key, first, last) in [
            ("creature-ame-en-peine", 272, 273),
            ("spell-allie-planaire", 114, 115),
            ("equipment-bouclier", 98, 98),
        ] {
            let item = entry(key);
            assert_eq!(item["page"], first);
            assert_eq!(item["pageEnd"], last);
        }
        assert_eq!(entry("equipment-bouclier")["text"], "+2\n—\n—\n3 kg\n10 po");
        for (key, page, last_words) in [
            (
                "subclass-sous-classe-de-roublard-voleur",
                86,
                "rang moins 10.",
            ),
            ("background-soldat", 87, "ou (B) 50 po"),
            ("species-tieffelin", 91, "ténèbres"),
            (
                "feat-faveur-du-destin",
                94,
                "pouvoir y recourir de nouveau.",
            ),
            ("spell-zone-de-verite", 186, "vrai dans son esprit."),
            ("rule-zone-d-effet", 202, "de son côté de l’obstacle."),
            ("magicItem-yeux-de-lynx", 266, "60 cm."),
        ] {
            let item = entry(key);
            assert_eq!(item["pageEnd"], page, "{key}");
            assert!(
                item["text"].as_str().unwrap().ends_with(last_words),
                "{key}"
            );
        }
    }

    #[test]
    fn spell_metadata_keeps_full_components_and_explicit_rules() {
        let catalog: serde_json::Value = serde_json::from_str(DATA).unwrap();
        let spell = |key| {
            catalog["entries"]
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["key"] == key)
                .unwrap()
        };
        let alarm = spell("spell-alarme");
        assert_eq!(alarm["ritual"], true);
        assert_eq!(alarm["classes"], serde_json::json!(["Magicien", "Rôdeur"]));
        let blessing = spell("spell-benediction");
        assert_eq!(blessing["concentration"], true);
        assert!(blessing["components"]
            .as_str()
            .unwrap()
            .ends_with("minimale de 5 po)"));
        assert_eq!(blessing["savingThrows"], serde_json::json!([]));
        let fireball = spell("spell-boule-de-feu");
        assert_eq!(fireball["savingThrows"], serde_json::json!(["Dextérité"]));
        assert_eq!(fireball["effectTypes"], serde_json::json!(["Dégâts"]));
        assert!(fireball["scaling"].as_str().unwrap().contains("1d6"));
        let fire_bolt = spell("spell-trait-de-feu");
        assert_eq!(fire_bolt["level"], 0);
        assert!(fire_bolt["scaling"].as_str().unwrap().contains("4d10"));
    }

    #[test]
    fn equipment_metadata_covers_rows_tools_and_magic_requirements() {
        let catalog: serde_json::Value = serde_json::from_str(DATA).unwrap();
        let entry = |key| {
            catalog["entries"]
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["key"] == key)
                .unwrap()
        };
        let equipment = |key| &entry(key)["equipmentReading"];
        assert_eq!(equipment("equipment-epee-longue")["mastery"], "Sape");
        assert_eq!(equipment("equipment-cotte-de-mailles")["armorClass"], "16");
        assert_eq!(
            equipment("equipment-materiel-d-alchimiste-50-po")["weightKg"],
            4.0
        );
        let cape = equipment("magicItem-cape-de-protection");
        assert_eq!(cape["attunement"], "Harmonisation requise");
        assert!(cape.get("price").is_none());
        assert_eq!(
            entry("equipment-hache-a-deux-mains-1d12-tranchants")["name"],
            "Hache à deux mains"
        );
        assert!(equipment("equipment-table-des-armes").is_null());
        let kit = entry("equipment-trousse-de-soins-5-po");
        assert!(kit["text"].as_str().unwrap().ends_with("(Médecine)."));
    }

    #[test]
    fn exact_entry_navigation_returns_real_pages_links_and_unresolved_references() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("entry-nav.sqlite"))
                .await
                .unwrap();
            seed(&db).await.unwrap();
            let id: String = sqlx::query_scalar(
                "SELECT id FROM rule_entries WHERE name='Druide' AND kind='class'",
            )
            .fetch_one(&db)
            .await
            .unwrap();
            let exact = |id| Search {
                search: String::new(),
                detail: String::new(),
                kind: None,
                challenge: None,
                level: None,
                offset: 0,
                entry_id: Some(id),
                facets: Vec::new(),
            };
            let mut rows = search_entries(&db, exact(id.clone())).await.unwrap();
            assert_eq!(rows.len(), 1);
            let nav = rows.remove(0).navigation.unwrap();
            let pages = nav.pages.unwrap();
            assert_eq!((pages[0].page, pages.last().unwrap().page), (43, 48));
            let links = nav.relations.unwrap();
            assert!(links
                .iter()
                .any(|entry| entry.label == "Sorts de la classe" && entry.level == Some(0)));
            let subclass = links
                .iter()
                .find(|entry| entry.label == "Sous-classe")
                .unwrap();
            assert!(subclass.name.ends_with("Cercle de la Terre"));
            assert!(nav
                .unresolved
                .unwrap()
                .iter()
                .any(|entry| entry.name == "Dons"));
            let mut subclass_rows = search_entries(&db, exact(subclass.id.clone()))
                .await
                .unwrap();
            let subclass = subclass_rows.remove(0);
            assert!(subclass.text.contains("Niveau"));
            assert!(subclass
                .navigation
                .unwrap()
                .relations
                .unwrap()
                .iter()
                .any(|entry| entry.id == id));
            assert!(search_entries(&db, exact("invalid".into())).await.is_err());
        });
    }

    #[test]
    fn search_facets_combine_all_constraints_and_count_the_filtered_results() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("facets.sqlite"))
                .await
                .unwrap();
            seed(&db).await.unwrap();
            let query = |kind: &str, terms: &[(&str, &str)]| Search {
                search: String::new(),
                detail: String::new(),
                kind: Some(kind.to_owned()),
                challenge: None,
                level: None,
                offset: 0,
                entry_id: None,
                facets: terms
                    .iter()
                    .map(|(key, value)| SearchFacet {
                        key: (*key).into(),
                        value: (*value).into(),
                    })
                    .collect(),
            };
            let mut goblin = query(
                "creature",
                &[("size", "p"), ("movement", "marche"), ("dexterity", "15")],
            );
            goblin.search = "chef-gobelin".into();
            goblin.detail = "desengagement".into();
            goblin.challenge = Some("1".into());
            let rows = search_entries(&db, goblin).await.unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!((&*rows[0].name, rows[0].total_count), ("Chef gobelin", 1));
            for size in ["m", "p"] {
                let mut undead = query("creature", &[("size", size), ("movement", "vol")]);
                undead.search = "ame-en-peine".into();
                let rows = search_entries(&db, undead).await.unwrap();
                assert_eq!(rows.len(), 1);
            }
            let spells = search_entries(
                &db,
                query("spell", &[("classes", "rodeur"), ("concentration", "yes")]),
            )
            .await
            .unwrap();
            assert!(!spells.is_empty());
            assert!(spells.iter().all(|entry| entry.concentration == Some(true)
                && entry
                    .spell_reading
                    .as_ref()
                    .unwrap()
                    .classes
                    .iter()
                    .any(|name| name == "Rôdeur")));
            let unknown = search_entries(&db, query("equipment", &[("attunement", "unknown")]))
                .await
                .unwrap();
            assert!(!unknown.is_empty());
            let mundane = search_entries(&db, query("equipment", &[("attunement", "no")]))
                .await
                .unwrap();
            assert!(mundane.is_empty());
            let cape = search_entries(
                &db,
                query(
                    "magicItem",
                    &[("rarity", "peu-courant"), ("attunement", "yes")],
                ),
            )
            .await
            .unwrap();
            assert!(!cape.is_empty());
            assert!(cape.iter().all(|entry| entry
                .equipment_reading
                .as_ref()
                .unwrap()
                .attunement
                .as_ref()
                .is_some_and(|text| text.starts_with("Harmonisation"))));
            assert!(search_entries(&db, query("spell", &[("size", "p")]))
                .await
                .is_err());
        });
    }

    #[test]
    fn pinned_catalog_is_complete_enough_to_detect_extraction_regressions_and_idempotent() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("catalog.sqlite"))
                .await
                .unwrap();
            seed(&db).await.unwrap();
            seed(&db).await.unwrap();
            let count: i64 =
                sqlx::query_scalar("SELECT count(*) FROM rule_entries WHERE kind='creature'")
                    .fetch_one(&db)
                    .await
                    .unwrap();
            assert_eq!(count, 330);
            let broken:i64=sqlx::query_scalar("SELECT count(*) FROM rule_entries WHERE source_reference IS NULL OR length(name)=0").fetch_one(&db).await.unwrap();
            assert_eq!(broken, 0);
        });
    }
}

#[tauri::command]
pub async fn compendium_copy_creature(
    window: WebviewWindow,
    pool: State<'_, SqlitePool>,
    campaign: String,
    id: String,
) -> Result<String> {
    contracts::gm(&window)?;
    contracts::id(&campaign)?;
    reference_id(&id)?;
    copy_creature(&pool, &campaign, &id).await
}

fn reference_id(id: &str) -> Result<()> {
    if uuid::Uuid::parse_str(id)
        .is_ok_and(|parsed| parsed.get_version_num() == 5 && parsed.to_string() == id)
    {
        Ok(())
    } else {
        Err(Error::invalid("Identifiant de référence invalide."))
    }
}

pub(crate) async fn copy_creature(
    pool: &SqlitePool,
    campaign: &str,
    source_id: &str,
) -> Result<String> {
    let (name, payload): (String, String) = sqlx::query_as(
        "SELECT name,payload_json FROM rule_entries
        WHERE id=? AND ruleset_id=? AND kind='creature' AND source_reference LIKE 'SRD-FR-521:p.%'",
    )
    .bind(source_id)
    .bind(RULESET_ID)
    .fetch_one(pool)
    .await?;
    let payload: serde_json::Value = serde_json::from_str(&payload)
        .map_err(|_| Error::invalid("Entrée de référence illisible."))?;
    let name: String = name.chars().take(105).collect::<String>() + " (variante)";
    let profile = creature_profile(&payload)?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = contracts::now();
    let saved=sqlx::query("INSERT INTO creature_templates(id,campaign_id,name,source_entry_id,armor_class,hp_max,speed_m,statblock_json,private_notes,created_at_ms,updated_at_ms)
        SELECT ?,id,?,?,?,?,?,?,?,?,? FROM campaigns WHERE id=? AND archived=0 AND ruleset_id=?")
        .bind(&id).bind(name).bind(source_id).bind(payload["armorClass"].as_i64()).bind(payload["hp"].as_i64()).bind(payload["walkM"].as_f64())
        .bind(serde_json::json!({"dnd2024V1":profile}).to_string()).bind("").bind(now).bind(now)
        .bind(campaign).bind(RULESET_ID).execute(pool).await?;
    if saved.rows_affected() != 1 {
        return Err(Error::invalid("Choisissez une campagne D&D 2024 active."));
    }
    Ok(id)
}

fn creature_profile(payload: &serde_json::Value) -> Result<crate::dnd2024::Profile> {
    let stats = &payload["statBlock"];
    let mut profile = serde_json::json!({
        "abilities": payload["abilities"],
        "saves": payload["saves"],
        "movementM": payload["movementM"],
        "proficiencyOverride": payload["proficiency"],
        "initiativeOverride": payload["initiative"],
        "creature": {
            "category": payload["classification"].as_str().unwrap_or_default(),
            "challenge": payload["challenge"].as_str().unwrap_or_default(),
            "hpFormula": payload["hpFormula"].as_str().unwrap_or_default(),
            "movementNotes": stats["speedDescription"].as_str().unwrap_or_default(),
        }
    });
    for key in [
        "features",
        "resources",
        "senses",
        "languages",
        "resistances",
        "vulnerabilities",
        "immunities",
        "conditionImmunities",
    ] {
        if let Some(value) = stats.get(key) {
            profile[key] = value.clone();
        }
    }
    let checked: crate::dnd2024::Profile = serde_json::from_value(profile)
        .map_err(|_| Error::invalid("Profil de référence illisible."))?;
    checked.validate()?;
    Ok(checked)
}

#[cfg(test)]
mod variant_tests {
    use super::*;
    #[test]
    fn copy_preserves_official_source_and_structured_creature() {
        tauri::async_runtime::block_on(async {
            let folder = tempfile::tempdir().unwrap();
            let db = crate::database::open(&folder.path().join("variant.sqlite"))
                .await
                .unwrap();
            seed(&db).await.unwrap();
            let (campaign, _) = crate::test_support::workspace(&db).await;
            sqlx::query("UPDATE campaigns SET ruleset_id=? WHERE id=?")
                .bind(RULESET_ID)
                .bind(&campaign)
                .execute(&db)
                .await
                .unwrap();
            let creatures: Vec<(String, String)> =
                sqlx::query_as("SELECT id,name FROM rule_entries WHERE kind='creature'")
                    .fetch_all(&db)
                    .await
                    .unwrap();
            assert_eq!(creatures.len(), 330);
            for (id, name) in creatures {
                copy_creature(&db, &campaign, &id)
                    .await
                    .unwrap_or_else(|error| panic!("{name}: {error:?}"));
            }
            let goblin_json: String = sqlx::query_scalar(
                "SELECT json_extract(statblock_json,'$.dnd2024V1')
                 FROM creature_templates WHERE name='Chef gobelin (variante)'",
            )
            .fetch_one(&db)
            .await
            .unwrap();
            let goblin: serde_json::Value = serde_json::from_str(&goblin_json).unwrap();
            assert_eq!(goblin["abilities"].as_object().unwrap().len(), 6);
            assert_eq!(goblin["saves"].as_object().unwrap().len(), 6);
            let features = goblin["features"].as_array().unwrap();
            let grouped: Vec<_> = features
                .iter()
                .map(|feature| {
                    (
                        feature["name"].as_str().unwrap(),
                        feature["category"].as_str().unwrap(),
                    )
                })
                .collect();
            assert_eq!(
                grouped,
                [
                    ("Attaques multiples", "action"),
                    ("Cimeterre", "action"),
                    ("Arc court", "action"),
                    ("Fuite agile", "bonus"),
                    ("Attaque redirigée", "reaction"),
                ]
            );
            assert!(features[4]["description"]
                .as_str()
                .unwrap()
                .contains("Déclencheur"));
            let dragon: String = sqlx::query_scalar(
                "SELECT statblock_json FROM creature_templates WHERE name='Dragon rouge adulte (variante)'",
            )
            .fetch_one(&db)
            .await
            .unwrap();
            assert!(dragon.contains("Souffle de feu (recharge 5–6)"));
            assert!(dragon.contains("3/jour, ou 4/jour dans son antre"));
            let source: String = sqlx::query_scalar(
                "SELECT id FROM rule_entries WHERE name='Aboleth' AND kind='creature'",
            )
            .fetch_one(&db)
            .await
            .unwrap();
            let id = copy_creature(&db, &campaign, &source).await.unwrap();
            let (link,armor,hp,notes,strength,save):(String,i64,i64,String,i64,i64)=sqlx::query_as("SELECT source_entry_id,armor_class,hp_max,private_notes,
                json_extract(statblock_json,'$.dnd2024V1.abilities.strength'),json_extract(statblock_json,'$.dnd2024V1.saves.wisdom.explicitBonus')
                FROM creature_templates WHERE id=?").bind(id).fetch_one(&db).await.unwrap();
            assert_eq!((link, armor, hp, strength, save), (source, 17, 150, 21, 6));
            assert!(notes.is_empty());
            let level:i64=sqlx::query_scalar("SELECT json_extract(payload_json,'$.level') FROM rule_entries WHERE name='Alarme' AND kind='spell'").fetch_one(&db).await.unwrap();
            assert_eq!(level, 1);
        });
    }
}
