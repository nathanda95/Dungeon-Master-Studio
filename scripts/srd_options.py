"""Build links from named relationships in the pinned French SRD."""
import collections
import re

OPTION_KINDS = {"class", "subclass", "species", "background", "feat", "rule", "condition"}
TITLE_CONTINUATIONS = {
    "Sous-classe de Barbare :": "Voie du Berserker",
    "Sous-classe de Barde :": "Collège du Savoir",
    "Sous-classe de Clerc : Domaine": "de la Vie",
    "Sous-classe de Druide :": "Cercle de la Terre",
    "Sous-classe d’Ensorceleur :": "Sorcellerie draconique",
    "Sous-classe de Moine : Credo de": "la Paume",
    "Sous-classe d’Occultiste :": "Protecteur Fiélon",
    "Sous-classe de Paladin : Serment de": "Dévotion",
}


def option_pages(lines):
    pages = collections.defaultdict(list)
    for page, text, _, _ in lines:
        pages[page].append(text)
    return [{"page": page, "text": "\n".join(content)} for page, content in pages.items()]


def option_relations(entries, slug):
    exact_names = collections.defaultdict(list)
    for entry in entries:
        base_name = re.sub(r"\s+\[[^\]]+\]$", "", entry["name"])
        exact_names[slug(base_name)].append(entry)
    classes = {entry["name"]: entry for entry in entries if entry["kind"] == "class"}
    relations, unresolved = collections.defaultdict(dict), collections.defaultdict(set)

    def relate(source, target, label, inverse):
        if source["id"] == target["id"]:
            return
        relations[source["id"]][target["id"], label] = {
            "id": target["id"], "name": target["name"], "label": label,
            "page": target["page"], "level": target.get("level"),
        }
        relations[target["id"]][source["id"], inverse] = {
            "id": source["id"], "name": source["name"], "label": inverse,
            "page": source["page"], "level": source.get("level"),
        }

    def resolve(source, text, match_kinds, label, inverse):
        matches = [item for item in exact_names[slug(text)] if item["kind"] in match_kinds]
        if len(matches) == 1:
            relate(source, matches[0], label, inverse)
        else:
            unresolved[source["id"]].add((text, "ambiguë" if matches else "non indexée"))

    for entry in entries:
        kind = entry["kind"]
        if kind == "subclass":
            parent = re.match(r"Sous-classe (?:de |d’)([^:]+):", entry["name"])
            if parent:
                resolve(entry, parent[1].strip(), {"class"}, "Classe", "Sous-classe")
        if kind == "spell":
            for name in entry.get("classes", []):
                if name in classes:
                    relate(classes[name], entry, "Sorts de la classe", "Classe")
                else:
                    unresolved[entry["id"]].add((name, "classe non indexée"))
        if kind == "background":
            feat = re.search(r"^Don\s*:\s*([^\n(]+)", entry["text"], re.M)
            if feat:
                resolve(entry, feat[1].strip(), {"feat"}, "Don", "Historique")
        if kind in OPTION_KINDS:
            for quoted in re.findall(r"(?:Lire aussi|cf\.)\s*«\s*([^»]+?)\s*»", entry["text"], re.I):
                label = " ".join(quoted.split())
                resolve(entry, label, OPTION_KINDS | {"spell"}, "Référence", "Entrée liée")

    report = []
    for entry in entries:
        if links := relations[entry["id"]]:
            entry["relations"] = sorted(links.values(), key=lambda item: (
                item["label"], item["level"] if item["level"] is not None else -1, slug(item["name"]), item["id"],
            ))
        if gaps := unresolved[entry["id"]]:
            entry["unresolvedReferences"] = [
                {"name": name, "reason": reason} for name, reason in sorted(gaps)
            ]
            report.append({"key": entry["key"], "page": entry["page"], "references": entry["unresolvedReferences"]})

    return {
        "counts": dict(collections.Counter(entry["kind"] for entry in entries if entry["kind"] in OPTION_KINDS)),
        "linkedEntries": sum("relations" in entry for entry in entries),
        "unresolved": report,
        "scope": "Aptitudes conservées dans les pages de leur classe ou sous-classe. "
                 "Relations issues des intitulés, classes listées dans les sorts et renvois explicites. "
                 "Les chapitres non indexés et les correspondances ambiguës restent signalés.",
    }
