#!/usr/bin/env python3
"""Télécharge des exemples de l'API FFV pour les tests et retire toute donnée d'autres personnes."""
import json, pathlib, time, urllib.request

API = "https://regates.ffvoile.fr/api"
LIC = "1443697B"
UA = "regates.arthurp.fr (site personnel de résultats de voile)"
OUT = pathlib.Path(__file__).resolve().parent.parent / "tests" / "fixtures"
INTERDITS = {"dateDeNaissance", "photoUrl", "commissaireResultats", "contact", "infos", "worldSailingId"}


def get(path):
    req = urllib.request.Request(API + path, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=20) as r:
        data = json.load(r)
    time.sleep(1)
    return data


def purge(o):
    if isinstance(o, dict):
        return {k: purge(v) for k, v in o.items() if k not in INTERDITS}
    if isinstance(o, list):
        return [purge(v) for v in o]
    return o


def anonyme(p):
    p = dict(p)
    p.update(nom="ANONYME", prenom="X", noLicence="0000000X")
    return p


def epreuve(data):
    for res in data["resultats"]:
        miens = [b for b in res["details"] if any(m.get("noLicence") == LIC for m in b.get("equipe") or [])]
        autres = [b for b in res["details"] if b not in miens][:1]
        garde = []
        for b in miens:
            b = dict(b)
            b["equipe"] = [m if m.get("noLicence") == LIC else anonyme(m) for m in b["equipe"]]
            garde.append(b)
        for b in autres:
            b = dict(b)
            b.update(nomBateau="Bateau", noVoile="FRA0")
            b["equipe"] = [anonyme(m) for m in b.get("equipe") or []]
            garde.append(b)
        res["details"] = garde
    return data


def competition(data):
    site = (data.get("contact") or {}).get("siteWeb")
    data = {k: v for k, v in data.items() if k != "contact"}
    data["contact"] = {"siteWeb": site}
    return data


def ecrire(nom, data, garder_contact=False):
    propre = purge(data)
    if garder_contact:
        propre["contact"] = data["contact"]
    (OUT / nom).write_text(json.dumps(propre, ensure_ascii=False, indent=1) + "\n")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    ecrire("annees.json", get(f"/licencies/{LIC}/annees-pratique/"))
    ecrire("resultats_2026.json", get(f"/licencies/{LIC}/resultats/?annee=2026"))
    ecrire("classements_2026.json", get(f"/licencies/{LIC}/classements/?annee=2026"))
    ecrire("competition_139390.json", competition(get("/competitions/139390/")), garder_contact=True)
    ecrire("epreuve_289686.json", epreuve(get("/epreuves/289686/resultats/")))


if __name__ == "__main__":
    main()
