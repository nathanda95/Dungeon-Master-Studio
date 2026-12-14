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
            yield spans[0]["size"], spans[0]["font"], text


def extract(doc):
    records, used = [], set()
    current = None
    origins = None
    active_spells = False
    active_magic = False

    def emit(kind, name, page, lines):
        text = "\n".join(lines).strip()
        if not text:
            return
        key = f"{kind}-{slug(name)}"
        if key in used:
            key += f"-p{page}"
        if key in used:
            raise ValueError(f"Titre ambigu : {page}, {name}")
        used.add(key)
        info = {}
        if kind == "creature":
            match = re.search(r"\bFP\s+(\d+(?:/\d+)?)", text, re.I)
            if match:
                info["challenge"] = match[1]
            for label, key_name in (("CA", "armorClass"), ("PV", "hp"), ("Initiative", "initiative")):
                match = re.search(rf"^{label}\s+([+\-−]?\d+)", text, re.I | re.M)
                if match:
                    info[key_name] = int(match[1].replace("−", "-"))
            abilities, saves = {}, {}
            for abbreviation, ability in zip(("For","Dex","Con","Int","Sag","Cha"),
                ("strength","dexterity","constitution","intelligence","wisdom","charisma")):
                score = re.search(rf"^{abbreviation}[ \t]+(\d{{1,2}})\b\s*([+−-]\d+)\s*([+−-]?\d+)", text, re.M | re.I)
                if score and 1 <= int(score[1]) <= 30:
                    abilities[ability] = int(score[1])
                    saves[ability] = {"explicitBonus":int(score[3].replace("−","-"))}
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
        if kind == "spell":
            info["classification"] = text.splitlines()[0]
            for label, key_name in (("Temps d’incantation","castingTime"),("Portée","range"),
                ("Composantes","components"),("Durée","duration")):
                match = re.search(rf"^{label}\s*:\s*([^\n]+)", text, re.M | re.I)
                if match:
                    info[key_name] = match[1]
            info["school"] = info["classification"].split()[0]
            info["concentration"] = info.get("duration", "").casefold().startswith("concentration")
            info["ritual"] = "rituel" in info.get("castingTime", "").casefold()
            match = re.search(r"\b([1-9])(?:er|e) niveau\b", info["classification"], re.I)
            if match:
                info["level"] = int(match[1])
            elif re.search(r"\bmineur[e]?\b", info["classification"], re.I):
                info["level"] = 0
        records.append(dict(id=str(uuid.uuid5(uuid.NAMESPACE_URL, SOURCE + "#" + key)), key=key, kind=kind, name=name, search=slug(name), page=page, text=text, **info))

    for i, page in enumerate(doc, 1):
        for size, font, text in page_lines(page):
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
            elif current and (current[0] == "creature" and size < 17 or current[0] != "creature" and i <= current[2]+3):
                current[3].append(text)
    if current:
        emit(*current)
    for i, label in ((97, "Table des armes"),(98, "Table des armures")):
        page = doc[i-1]
        emit("equipment", label, i, [text for _, _, text in page_lines(page)])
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
            emit("equipment", ordered[0][1], i, [value for _,value in ordered[1:]])
    return records


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pdf", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if hashlib.sha256(args.pdf.read_bytes()).hexdigest() != SHA256:
        parser.error("Le SHA-256 du PDF ne correspond pas à la version française épinglée.")
    with pymupdf.open(args.pdf) as doc:
        entries = extract(doc)
    report = collections.Counter(entry["kind"] for entry in entries)
    if report["creature"] < 300 or report["spell"] < 280:
        parser.error("Extraction incomplète. Contrôler les limites des sections.")
    unresolved = [e["name"] for e in entries if e["kind"] == "creature" and (not all(key in e for key in ("challenge","armorClass","hp")) or len(e["abilities"])!=6 or len(e["saves"])!=6)]
    print(json.dumps({"count": report, "creaturesToReview": unresolved}, ensure_ascii=False), file=sys.stderr)
    args.output.write_text(json.dumps({
        "version": "5.2.1", "indexRevision": 1, "language": "fr", "source": SOURCE, "sha256": SHA256,
        "license": "https://creativecommons.org/licenses/by/4.0/legalcode",
        "attribution": ATTRIBUTION, "entries": entries,
    }, ensure_ascii=False, separators=(",",":")) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
