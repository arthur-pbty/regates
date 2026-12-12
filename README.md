# Régates

[regates.arthurp.fr](https://regates.arthurp.fr) : toutes les régates d'Arthur Puechberty depuis 2018, collectées automatiquement depuis l'API publique de la FFVoile, avec le lieu (OpenStreetMap) et la météo du jour (Open-Meteo).

## Fonctionnalités

- Accueil : chiffres, palmarès, progression, carte des plans d'eau et liste filtrable de toutes les régates (année, bateau, niveau).
- Une page par régate : résultat officiel, bateau et rôle à bord, manches, lieu, météo du jour et participations précédentes.
- Collecte automatique chaque lundi à 6 h (heure de Paris) ; les nouvelles pages sont signalées aux moteurs de recherche par IndexNow.
- Contenu manuel dans `content/` : photo, régates hors FFVoile, corrections de lieux, alias.
- Pages Mentions légales et Confidentialité, sitemap, image de partage.

## Langues

Le français est à la racine, l'anglais sous `/en/` (`/en/regates/<slug>/`, `/en/legal-notice`, `/en/privacy`). Dates, ordinaux, milliers, rôles à bord et rose des vents sont traduits ; les noms d'épreuves de la FFVoile restent tels qu'ils sont publiés. Chaque page indique ses deux versions (`hreflang` fr, en et x-default), envoie l'en-tête `Content-Language` et propose un bouton FR/EN ; un bandeau suggère l'autre langue selon le navigateur, sans redirection, et sa fermeture est gardée dans le stockage local (`lang-hint-dismissed`). Le sitemap liste les deux versions.

## Organisation

- `src/` : serveur Axum, collecte FFVoile, lieux et météo, statistiques, gabarits Maud (`pages/`), module `langue.rs`.
- `content/` : `profil.toml`, `regates-manuelles.toml`, `lieux.toml`, `alias.toml`, `photo.jpg`.
- `assets/` : CSS, JavaScript, Leaflet, polices et images de partage, embarqués dans le binaire.
- `tests/` : analyse des réponses FFVoile, collecte, planification, statistiques, pages et serveur (avec fixtures).
- `docs/superpowers/` : conception et plans.

## Configuration

| Variable | Rôle |
| --- | --- |
| `DATA_DIR` | dossier du cache des régates (défaut `/data`) |
| `COLLECTE` | `0` pour désactiver la collecte |
| `INDEXNOW_KEY` | clé IndexNow, facultative |
| `BIND_ADDR` | adresse d'écoute |

## Développer

```bash
COLLECTE=0 DATA_DIR=data BIND_ADDR=127.0.0.1:8086 cargo run   # http://127.0.0.1:8086
cargo test
```

## Déployer

```bash
docker compose up -d --build   # port 8086, données dans le volume /data
```

En production, l'image est construite sur le PC puis chargée dans le LXC Docker du homelab (`docker save | docker load`), derrière Caddy.
