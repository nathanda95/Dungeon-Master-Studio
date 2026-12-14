"""Extract the pinned French SRD with PyMuPDF 1.26.7. Input must be the official PDF."""
import argparse
import collections
import hashlib
import json
import re
import sys
import unicodedata
import uuid
from pathlib import Path

import pymupdf

from srd_creatures import structured_creature
from srd_options import OPTION_KINDS, TITLE_CONTINUATIONS, option_pages, option_relations

PYMUPDF_VERSION = "1.26.7"
BASELINE_COUNTS = {
    "class": 12, "subclass": 12, "background": 4, "species": 9, "feat": 17,
    "equipment": 159, "spell": 339, "condition": 15, "rule": 140,
    "magicItem": 258, "creature": 330,
}
BASELINE_IDENTITIES = "836c9a9d616749a3c9d25295c6b2d1662ed0252da8e6ad1568458708aeb5193e"

# Each marker is the first line of content outside the entry, verified in the pinned PDF.
SECTION_BOUNDARIES = {
    "subclass-sous-classe-de-roublard-voleur": (87, "Origines des"),
    "background-soldat": (87, "Espèces des personnages"),
    "species-tieffelin": (92, "Dons"),
    "feat-faveur-du-destin": (95, "Vente d’équipement"),
    "spell-zone-de-verite": (187, "Glossaire de règles"),
    "rule-zone-d-effet": (203, "Boîte à outils"),
    "magicItem-yeux-de-lynx": (267, "Monstres"),
    "equipment-trousse-de-soins-5-po": (106, "Montures et véhicules"),
}

SHA256 = "480604d949a3bb77f639cf31c1e9e1e7ebb04ae481d943db662ba546828d94bf"
ATTRIBUTION = (
    "Cette œuvre inclut du matériel issu du System Reference Document 5.2.1 (« SRD 5.2.1 ») "
    "de Wizards of the Coast LLC, disponible à l’adresse https://www.dndbeyond.com/srd. "
    "Le SRD 5.2.1 est régi par la Licence Creative Commons Attribution 4.0 International, "
    "disponible à l’adresse https://creativecommons.org/licenses/by/4.0/legalcode."
)
SOURCE = "https://media.dndbeyond.com/compendium-images/srd/5.2/FR_SRD_CC_v5.2.1.pdf"


def slug(text):
    folded = unicodedata.normalize("NFKD", text.casefold())
    return re.sub(r"[^a-z0-9]+", "-", "".join(c for c in folded if not unicodedata.combining(c))).strip("-")


def page_lines(page):
    for block in page.get_text("dict")["blocks"]:
        for line in block.get("lines", ()):
            spans = line["spans"]
            if not spans:
                continue
            text = "".join(span["text"] for span in spans).strip().replace("\xa0", " ")
            if not text or text == "Document de Référence du Système 5.2.1":
                continue
            if line["bbox"][1] > page.rect.height - 65 and text == str(page.number + 1):
                continue
            font = spans[0]["font"]
            lead = []
            for span in spans:
                if span["font"] != font:
                    break
                lead.append(span["text"])
            yield spans[0]["size"], font, text, "".join(lead).lstrip().replace("\xa0", " ")


def extract(doc):
    records, used = [], set()
    current = None
    corrections = []
    origins = None
    active_spells = False
    active_magic = False

    def emit(kind, name, page, lines):
        identity_name = name
        if continuation := TITLE_CONTINUATIONS.get(name):
            if not lines or lines[0][1] != continuation:
                raise ValueError(f"Titre multiligne introuvable : {name}")
            name += " " + continuation
            lines = lines[1:]
        text = "\n".join(text for _, text, _, _ in lines).strip()
        if not text:
            return
        key = f"{kind}-{slug(identity_name)}"
        if key in used:
            key += f"-p{page}"
        if key in used:
            raise ValueError(f"Titre ambigu : {page}, {name}")
        used.add(key)
        info = {}
        if kind in OPTION_KINDS:
            info["optionPages"] = option_pages(lines)
        if kind == "creature":
            match = re.search(r"\bFP\s+(\d+(?:/\d+)?)", text, re.I)
            if match:
                info["challenge"] = match[1]
            for label, key_name in (("CA", "armorClass"), ("PV", "hp"), ("Initiative", "initiative")):
                match = re.search(rf"^{label}\s+([+\-−–]?\d+)", text, re.I | re.M)
                if match:
                    info[key_name] = int(match[1].replace("−", "-").replace("–", "-"))
            abilities, saves = {}, {}
            for abbreviation, ability in zip(("For","Dex","Con","Int","Sag","Cha"),
                ("strength","dexterity","constitution","intelligence","wisdom","charisma")):
                score = re.search(rf"^{abbreviation}[ \t]+(\d{{1,2}})\b\s*([+−–-]\d+)\s*([+−–-]?\d+)", text, re.M | re.I)
                if score and 1 <= int(score[1]) <= 30:
                    abilities[ability] = int(score[1])
                    saves[ability] = {"explicitBonus":int(score[3].replace("−","-").replace("–","-"))}
            info["abilities"], info["saves"] = abilities, saves
            speed = re.search(r"^Vitesse\s+(\d+(?:,\d+)?)\s*m",text,re.M|re.I)
            if speed:
                info["walkM"] = float(speed[1].replace(",","."))
            hp_formula = re.search(r"^PV\s+\d+\s+\(([^\n]*?)\)",text,re.M|re.I)
            if hp_formula:
                info["hpFormula"] = hp_formula[1]
            bonus = re.search(r"\bBM\s*\+(\d+)",text)
            if bonus:
                info["proficiency"] = int(bonus[1])
            movement = {}
            speeds = re.search(r"^Vitesse\s+([^\n]+)",text,re.M)
            if speeds:
                for source, key_name in (("vol","fly"),("nage","swim"),("escalade","climb"),("fouissement","burrow")):
                    recorded = re.search(rf"\b{source}\s+(\d+(?:,\d+)?)\s*m",speeds[1],re.I)
                    if recorded:
                        movement[key_name] = float(recorded[1].replace(",","."))
            info["movementM"] = movement
            info["classification"] = text.splitlines()[0]
            info["statBlock"], info["statBlockReview"] = structured_creature(lines)
        if kind == "spell":
            info.update(structured_spell(text))
            info["school"] = info["classification"].split()[0]
            if "duration" in info:
                info["concentration"] = info["duration"].casefold().startswith("concentration")
            if "castingTime" in info:
                info["ritual"] = "rituel" in info["castingTime"].casefold()
            match = re.search(r"\b([1-9])(?:er|e) niveau\b", info["classification"], re.I)
            if match:
                info["level"] = int(match[1])
            elif re.search(r"\bmineur[e]?\b", info["classification"], re.I):
                info["level"] = 0
        if kind in {"equipment", "magicItem"}:
            equipment = structured_equipment(kind, name, page, text)
            if equipment:
                name = equipment.pop("correctedName", name)
                info["equipmentReading"] = equipment
        records.append(dict(id=str(uuid.uuid5(uuid.NAMESPACE_URL, SOURCE + "#" + key)), key=key, kind=kind, name=name, search=slug(name), page=page, pageEnd=lines[-1][0], text=text, **info))

    for i, page in enumerate(doc, 1):
        for size, font, text, leader in page_lines(page):
            if current:
                key = f"{current[0]}-{slug(current[1])}"
                if SECTION_BOUNDARIES.get(key) == (i, text):
                    emit(*current)
                    corrections.append({"key": key, "page": i, "boundary": text})
                    current = None
            bold = "SemiBold" in font
            heading = bold and abs(size - 12) < 0.1
            if text == "Description des historiques":
                origins = "background"
            elif text == "Espèces des personnages":
                origins = None
            elif text == "Description des espèces":
                origins = "species"
            if text == "Description des sorts":
                active_spells = True
            if text == "Objets magiques de A à Z":
                active_magic = True
            kind = None
            if 272 <= i <= 380 and bold and 14.6 <= size <= 15.1:
                kind = "creature"
            elif 114 <= i <= 186 and active_spells and heading:
                kind = "spell"
            elif 220 <= i <= 266 and active_magic and heading:
                kind = "magicItem"
            elif 187 <= i <= 202 and heading:
                kind = "condition" if "[État]" in text else "rule"
            elif 87 <= i <= 91 and origins and heading:
                kind = origins
            elif 92 <= i <= 94 and heading:
                kind = "feat"
            elif 99 <= i <= 110 and heading and "(" in text:
                kind = "equipment"
            elif 30 <= i <= 86 and bold and 13.8 <= size <= 18.1:
                if text.startswith("Sous-classe"):
                    kind = "subclass"
                elif text in {"Barbare","Barde","Clerc","Druide","Ensorceleur","Guerrier","Magicien","Moine","Occultiste","Paladin","Rôdeur","Roublard"}:
                    kind = "class"
            if kind:
                if current:
                    emit(*current)
                current = (kind, text, i, [])
            elif current and (
                (current[0] == "creature" and size < 17)
                or (current[0] in {"class", "subclass"} and i <= 86)
                or (current[0] not in {"creature", "class", "subclass"} and i <= current[2]+3)
            ):
                current[3].append((i, text, font, leader))
    if current:
        emit(*current)
    for i, label in ((97, "Table des armes"),(98, "Table des armures")):
        page = doc[i-1]
        emit("equipment", label, i, [(i, text, font, leader) for _, font, text, leader in page_lines(page)])
        groups = collections.defaultdict(list)
        for block in page.get_text("dict")["blocks"]:
            for line in block.get("lines", ()):
                spans = line["spans"]
                if not spans or abs(spans[0]["size"] - 9.5) > 0.1:
                    continue
                x, y = line["bbox"][:2]
                text = "".join(span["text"] for span in spans).strip().replace("\xa0", " ")
                groups[round(y)].append((x, text))
        for _, row in sorted(groups.items()):
            ordered = sorted(row)
            if len(ordered) < 5 or not (ordered[0][0] < 90 and ordered[-1][0] > 490):
                continue
            if not re.fullmatch(r"[0-9 ,]+ p[ocae]", ordered[-1][1]):
                continue
            emit("equipment", ordered[0][1], i, [(i, value, "", "") for _, value in ordered[1:]])
    return records, corrections


def structured_equipment(kind, name, page, text):
    lines = text.splitlines()
    result = {}
    if name in {"Table des armes", "Table des armures"}:
        return None
    if kind == "equipment" and page in {97, 98}:
        # Page 97 places the damage next to the name in one extracted span.
        if page == 97 and name == "Hache à deux mains 1d12 tranchants" and len(lines) == 4:
            result["correctedName"] = "Hache à deux mains"
            lines.insert(0, "1d12 tranchants")
        if len(lines) != 5:
            return None
        first, second, third, weight, price = lines
        result.update(category="Arme" if page == 97 else "Armure", price=price)
        if page == 97:
            result.update(damage=first, properties=second, mastery=third)
        else:
            result.update(armorClass=first, properties=" · ".join(col for col in (second, third) if col != "—"))
        if name == "Bouclier":
            result["category"] = "Bouclier"
    elif kind == "equipment":
        result["category"] = "Outil" if any(line.startswith("Caractéristique :") for line in lines) else "Équipement"
        price = re.search(r"\((\d[\d ,]* p[ocae]|variable)\)$", name, re.I)
        if price:
            result["price"] = price[1]
        weight_label = re.search(r"^Poids\s*:\s*([^\n]+)", text, re.M | re.I)
        weight = weight_label[1] if weight_label else ""
    else:
        header = " ".join(lines[:4])
        rarity = r"rareté variable|très rare|rare|peu courante?|courante?|légendaire|artefact|variable"
        magic = re.match(rf"^([^,(]+(?:\([^)]*\))?)\s*,?\s+({rarity})\b", header, re.I)
        result["category"] = magic[1].strip() if magic else "Objet magique"
        if magic:
            result["rarity"] = magic[2].casefold()
            continuation = header[magic.end():]
            attunement = re.match(r"\s*\((Harmonisation[^)]+)\)", continuation, re.I)
            if attunement:
                result["attunement"] = attunement[1]
            elif re.match(r"\s*\(\+\d", continuation):
                result["rarity"] = lines[0].split("),", 1)[-1].strip() + " " + lines[1]
            else:
                result["attunement"] = "Non requise"
        weight = ""
    if known_weight := re.fullmatch(r"(\d+(?:,\d+)?) kg", weight.strip(), re.I):
        result["weightKg"] = float(known_weight[1].replace(",", "."))
    return {key: value for key, value in result.items() if value not in ("", "—")}


def structured_spell(text):
    lines = text.splitlines()
    info = {"classification": lines[0]}
    headers = ("Temps d’incantation", "Portée", "Composantes", "Durée")
    matches = [re.search(rf"^{label}[ \t]*:[ \t]*", text, re.M | re.I) for label in headers]
    if not all(matches) or [match.start() for match in matches] != sorted(match.start() for match in matches):
        return info
    info["classification"] = " ".join(text[:matches[0].start()].split())
    known_classes = {
        "Barbare", "Barde", "Clerc", "Druide", "Ensorceleur", "Guerrier",
        "Magicien", "Moine", "Occultiste", "Paladin", "Rôdeur", "Roublard",
    }
    class_text = re.search(r"\(([^()]+)\)$", info["classification"])
    if class_text:
        classes = [item.strip() for item in class_text[1].split(",")]
        if all(name in known_classes for name in classes):
            info["classes"] = classes
    for key, start, end in zip(("castingTime", "range", "components"), matches, matches[1:]):
        info[key] = " ".join(text[start.end():end.start()].split())
    duration_end = text.find("\n", matches[-1].end())
    if duration_end < 0:
        duration_end = len(text)
    info["duration"] = text[matches[-1].end():duration_end].strip()
    body = text[duration_end:].strip()
    info["description"] = body
    linear = " ".join(body.split())
    abilities = "Force|Dextérité|Constitution|Intelligence|Sagesse|Charisme"
    saves = re.findall(rf"\b(?:jets? de sauvegarde (?:de |d[’'])?|JS )({abilities})\b", linear, re.I)
    info["savingThrows"] = list(dict.fromkeys(save.capitalize() for save in saves))
    effects = {
        "Dégâts": r"\b\d+(?:d\d+)?(?:\s*\([^)]*\))?\s+dégâts\b",
        "Soins": r"\brécup[èé]r\w*\s+(?:jusqu’à\s+|un nombre de\s+)?\d+(?:d\d+)?\s+points? de vie\b",
        "Attaque de sort": r"\b(?:effectuez|effectue) (?:un jet d’attaque de sort|une attaque de sort)\b",
        "État": r"\b(?:subit|subissent) l’état\b",
    }
    info["effectTypes"] = [label for label, pattern in effects.items() if re.search(pattern, linear, re.I)]
    scaling = re.search(r"^(Emplacement de niveau supérieur|Amélioration de sort mineur)\.\s*", body, re.M | re.I)
    if scaling:
        info["scaling"] = body[scaling.end():].strip()
    return info


def search_fold(text):
    return slug(text.casefold().replace("œ", "oe").replace("æ", "ae"))


def index_search_fields(entry):
    entry["search"] = search_fold(entry["name"])
    entry["searchText"] = search_fold(entry["text"])
    facets = {}
    kind = entry["kind"]
    if kind == "creature":
        profile = entry["statBlock"]
        intro = re.split(r"^(?:CA|Initiative|Pv|Vitesse)\b", entry["text"], maxsplit=1, flags=re.M)[0]
        classification = " ".join(intro.split())
        sizes = r"(?:TP|P|M|G|TG|Gig)"
        subtype = re.fullmatch(rf"(.+?) de taille ({sizes}(?: ou {sizes})?),\s*(.+)", classification, re.I)
        swarm = re.fullmatch(rf"Nuée de taille ({sizes}) de (.+) de taille {sizes},\s*(.+)", classification, re.I)
        if swarm or subtype:
            type_name, size, alignment = subtype.groups() if subtype else (swarm[2], swarm[1], swarm[3])
            core, _, tags = type_name.partition("(")
            facets.update(creatureType=core, size="|" + "|".join(search_fold(value) for value in size.split(" ou ")) + "|",
                          alignment=alignment, tags=tags)
        facets.update(entry["abilities"])
        movement = {"fly": "vol", "swim": "nage", "climb": "escalade", "burrow": "fouissement"}
        movement_values = [label for key, label in movement.items() if entry["movementM"].get(key, 0) > 0]
        if entry.get("walkM", 0) > 0:
            movement_values.append("marche")
        facets.update(
            movement="|" + "|".join(movement_values) + "|",
            defense=" ".join(value for key in ("resistances", "vulnerabilities", "immunities", "conditionImmunities")
                             for value in profile.get(key, [])),
            trait=" ".join(feature["name"] for feature in profile["features"] if feature["category"] == "trait"),
        )
    elif kind == "spell":
        facets.update(
            school=entry.get("school"),
            castingTime=entry.get("castingTime"),
            classes="|" + "|".join(search_fold(name) for name in entry.get("classes", [])) + "|",
            effect=" ".join(entry.get("effectTypes", [])),
            ritual={True: "yes", False: "no"}.get(entry.get("ritual"), "unknown"),
            concentration={True: "yes", False: "no"}.get(entry.get("concentration"), "unknown"),
        )
    elif equipment := entry.get("equipmentReading"):
        facets.update((key, equipment.get(key)) for key in ("category", "price", "rarity", "properties", "mastery"))
        if rarity := equipment.get("rarity"):
            labels = re.findall(r"rareté variable|très rare|rare|peu courante?|courante?|légendaire|artefact|variable", rarity)
            facets["rarity"] = "|" + "|".join(search_fold(label).replace("courante", "courant") for label in labels) + "|"
        attunement = equipment.get("attunement")
        facets["attunement"] = "unknown" if not attunement else "no" if attunement == "Non requise" else "yes"
    entry["facets"] = {
        key: (value if key in {"movement", "classes", "rarity", "size"} else search_fold(str(value)))
        for key, value in facets.items() if value is not None
    }


def coverage(entries, corrections):
    counts = collections.Counter(entry["kind"] for entry in entries)
    identities = "\n".join(sorted(f"{entry['id']} {entry['key']}" for entry in entries))
    identity_hash = hashlib.sha256(identities.encode("utf-8")).hexdigest()
    deltas = {kind: counts[kind] - BASELINE_COUNTS.get(kind, 0)
              for kind in sorted(set(counts) | set(BASELINE_COUNTS))}
    if any(deltas.values()) or identity_hash != BASELINE_IDENTITIES:
        raise ValueError(f"Écart au corpus épinglé (effectifs : {deltas}, identités : {identity_hash}).")
    if {item["key"] for item in corrections} != SECTION_BOUNDARIES.keys():
        raise ValueError("Un repère de correction des limites de section est introuvable.")
    review, absent = [], []
    for entry in entries:
        kind = entry["kind"]
        fields = {}
        if kind == "creature":
            fields.update((key, False) for key in ("challenge", "armorClass", "hp", "initiative"))
            fields.update(
                hpFormula=not re.search(r"^PV[^\n]*\(", entry["text"], re.I | re.M),
                walkM=bool(re.search(r"^Vitesse[ \t]+(?:—|vol\b|nage\b|escalade\b|fouissement\b)", entry["text"], re.I | re.M)),
                proficiency=not re.search(r"\bBM\b", entry["text"]),
            )
        elif kind == "spell":
            fields.update((key, False) for key in ("school", "level", "castingTime", "duration",
                                                  "range", "components", "ritual", "concentration", "classes", "description"))
        summary = {"key": entry["key"], "page": entry["page"]}
        missing = [key for key, optional in fields.items() if not optional and key not in entry]
        if kind == "creature":
            missing.extend(key for key in ("abilities", "saves") if len(entry[key]) != 6)
            missing.extend(f"statBlock.{key}" for key in entry["statBlockReview"])
        explicit_absences = [key for key, optional in fields.items() if optional and key not in entry]
        if missing:
            review.append({**summary, "fields": missing})
        if explicit_absences:
            absent.append({**summary, "fields": explicit_absences})

    return {
        "source": SOURCE, "sha256": SHA256, "pymupdf": PYMUPDF_VERSION,
        "baselineCounts": BASELINE_COUNTS, "counts": dict(counts), "deltas": deltas,
        "identitySha256": identity_hash, "corrections": corrections,
        "entriesSpanningMultiplePages": sum(e["pageEnd"] > e["page"] for e in entries),
        "fieldsToReview": review, "fieldsAbsentFromExtractedText": absent,
        "scope": "Contrôle des champs extraits de base des créatures et des sorts. "
                 "Les autres catégories et champs demandent une validation métier dédiée.",
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pdf", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--report", type=Path, help="Enregistre le rapport de couverture au format JSON.")
    args = parser.parse_args()
    if args.report and args.report.resolve() in (args.output.resolve(), args.pdf.resolve()):
        parser.error("Le rapport doit utiliser un fichier distinct du PDF et du corpus.")
    if args.pdf.resolve() == args.output.resolve():
        parser.error("Le corpus doit utiliser un fichier distinct du PDF.")
    if pymupdf.VersionBind != PYMUPDF_VERSION:
        parser.error(f"PyMuPDF {PYMUPDF_VERSION} est requis (installé : {pymupdf.VersionBind}).")
    if hashlib.sha256(args.pdf.read_bytes()).hexdigest() != SHA256:
        parser.error("Le SHA-256 du PDF ne correspond pas à la version française épinglée.")
    with pymupdf.open(args.pdf) as doc:
        entries, corrections = extract(doc)
    for entry in entries:
        index_search_fields(entry)
    try:
        options = option_relations(entries, slug)
        report = coverage(entries, corrections)
        report["characterOptions"] = options
    except ValueError as error:
        parser.error(str(error))
    if args.report:
        args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "counts": report["counts"],
        "entriesSpanningMultiplePages": report["entriesSpanningMultiplePages"],
        "entriesToReview": len(report["fieldsToReview"]),
        "corrections": len(corrections),
    }, ensure_ascii=False), file=sys.stderr)
    args.output.write_text(json.dumps({
        "version": "5.2.1", "indexRevision": 7, "language": "fr", "source": SOURCE, "sha256": SHA256,
        "license": "https://creativecommons.org/licenses/by/4.0/legalcode",
        "attribution": ATTRIBUTION, "entries": entries,
    }, ensure_ascii=False, separators=(",",":")) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
