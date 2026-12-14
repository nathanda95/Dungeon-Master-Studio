"""Recognize French SRD stat block labels using the PDF's typography."""
import re

SECTION_CATEGORIES = {
    "Traits": "trait",
    "Actions": "action",
    "Actions Bonus": "bonus",
    "Réactions": "reaction",
    "Actions Légendaires": "legendary",
}
LABELS = {
    "Vulnérabilités": "vulnerabilities",
    "Résistances": "resistances",
    "Immunités": "immunities",
    "Sens": "senses",
    "Langues": "languages",
    "Vitesse": "speed",
}
CONDITIONS = {
    "À terre", "Agrippé", "Assourdi", "Aveuglé", "Charmé", "Effrayé",
    "Empoisonné", "Épuisement", "Étourdi", "Incapable d’agir", "Inconscient",
    "Invisible", "Neutralisé", "Paralysé", "Pétrifié", "Entravé",
}


def join_lines(parts):
    # Keep both the original spelling and discretionary hyphens in the source text.
    result = ""
    for part in parts:
        if result.endswith("-") and part[:1].islower():
            result += part
        else:
            result = f"{result} {part}".strip()
    return result


def structured_creature(lines):
    references, sections, review = {}, [], []
    section = None
    label = None
    for _, text, font, leader in lines:
        if font == "GillSans" and text in SECTION_CATEGORIES:
            section = {"category": SECTION_CATEGORIES[text], "lines": []}
            sections.append(section)
            label = None
        elif section is not None:
            section["lines"].append((text, font, leader))
        elif font == "Optima-Bold":
            label = LABELS.get(leader)
            if label:
                references[label] = [text[len(leader):].strip()]
        elif font == "Optima-Regular" and label:
            references[label].append(text)
        else:
            label = None

    details = {"features": [], "resources": []}
    for key, parts in references.items():
        value = join_lines(parts)
        if key == "speed":
            details["speedDescription"] = value
        elif key == "immunities":
            # Capitalized condition labels distinguish them from damage types in the SRD.
            parts = re.split(r"\s*[,;]\s*", value)
            conditions = [item for item in parts if item in CONDITIONS]
            damage = [item for item in parts if item and item not in CONDITIONS]
            if any(not re.fullmatch(r"[a-zà-ÿ]+", item) for item in damage):
                details["immunities"] = [value]
                review.append("Immunités à vérifier")
            else:
                details["immunities"] = damage
                details["conditionImmunities"] = conditions
        else:
            # Keep qualifiers such as « sous forme de chauve-souris » with their values.
            details[key] = [value] if value and value != "—" else []

    for section in sections:
        category = section["category"]
        items = []
        for text, font, leader in section["lines"]:
            if font == "Optima-BoldItalic" and leader.strip():
                body = text[len(leader):].strip()
                if items and items[-1][0].count("(") > items[-1][0].count(")") and not items[-1][1]:
                    old_name, _ = items[-1]
                    items[-1] = (join_lines([old_name, leader]), [body] if body else [])
                else:
                    items.append((leader.strip(), [body] if body else []))
            elif items:
                items[-1][1].append(text)
            else:
                items.append(("", [text]))
        for marker, body in items:
            title, *inline = re.split(r"\.(?:\s+|$)", marker.strip(), maxsplit=1)
            if inline and inline[0]:
                body.insert(0, inline[0])
            description = join_lines(part for part in body if part)
            has_separator = bool(inline) or description.startswith(".")
            if description.startswith("."):
                description = description[1:].lstrip()
            if not title:
                title = "Utilisations d’action légendaire" if category == "legendary" else "Texte de la rubrique"
                if category != "legendary":
                    review.append(next(label for label, key in SECTION_CATEGORIES.items() if key == category))
            elif not has_separator:
                review.append(next(label for label, key in SECTION_CATEGORIES.items() if key == category))
            feature = {"name": title, "description": description, "category": category}
            # Fixed daily uses can be copied without interpreting contextual variants.
            uses = re.search(r"\(([1-9]\d*)/jour\)$", title, re.I)
            if uses and not any(resource["name"] == title for resource in details["resources"]):
                details["resources"].append({
                    "name": title, "maximum": int(uses[1]), "remaining": int(uses[1]), "recovery": "manual",
                })
                feature["resource"] = title
            # Dice recharge and contextual limits stay in the title and description.
            details["features"].append(feature)
    if not sections:
        review.append("Rubriques du profil")
    return details, sorted(set(review))
