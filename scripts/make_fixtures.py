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


def brut(url, nom):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=20) as r:
        (OUT / nom).write_bytes(r.read())
    time.sleep(1)


def externes():
    """Réponses des services de lieu et de météo pour le GPEN 2026 (Rade de Brest)."""
    lat, lon, d1, d2 = 48.30, -4.40, "2026-05-14", "2026-05-16"
    brut("https://archive-api.open-meteo.com/v1/archive?latitude=%s&longitude=%s&start_date=%s&end_date=%s"
         "&hourly=wind_speed_10m,wind_gusts_10m,wind_direction_10m,temperature_2m&wind_speed_unit=kn"
         "&timezone=Europe%%2FParis" % (lat, lon, d1, d2), "openmeteo_archive.json")
    brut("https://marine-api.open-meteo.com/v1/marine?latitude=%s&longitude=%s&start_date=%s&end_date=%s"
         "&hourly=wave_height&timezone=Europe%%2FParis" % (lat, lon, d1, d2), "openmeteo_marine.json")
    brut("https://api-adresse.data.gouv.fr/search/?limit=1&q=22%20rue%20Yves%20Le%20Gallo%2029160%20Crozon", "ban.json")
    (OUT / "nominatim_vide.json").write_text("[]\n")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    ecrire("annees.json", get(f"/licencies/{LIC}/annees-pratique/"))
    ecrire("resultats_2026.json", get(f"/licencies/{LIC}/resultats/?annee=2026"))
    ecrire("classements_2026.json", get(f"/licencies/{LIC}/classements/?annee=2026"))
    ecrire("competition_139390.json", competition(get("/competitions/139390/")), garder_contact=True)
    ecrire("epreuve_289686.json", epreuve(get("/epreuves/289686/resultats/")))


if __name__ == "__main__":
    main()
    externes()
