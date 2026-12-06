# regates

[regates.arthurp.fr](https://regates.arthurp.fr) : toutes les régates d'Arthur Puechberty, collectées automatiquement
depuis l'API publique de la FFVoile, avec le lieu (OpenStreetMap) et la météo du jour (Open-Meteo).

Un binaire Rust (axum) sert les pages et relance la collecte chaque lundi ; les données sont gardées dans `/data`.

```bash
docker compose up -d --build   # http://localhost:8086
```

Contenu manuel dans `content/` : photo, régates hors FFV, corrections de lieux. Voir `docs/superpowers/specs/`.
