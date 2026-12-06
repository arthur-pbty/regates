# regates.arthurp.fr — conception

## Intention

Un site qui répond à la question « qui est Arthur Puechberty en voile, et est-il bon ? »
avec **uniquement des faits** : toutes ses régates, ses résultats et ce qu'ils valent,
récupérés automatiquement. Il doit marcher pour trois publics :

- **Les gens de la voile** : vérifier vite et précisément (place / nombre de coureurs,
  niveau de chaque compétition, manches, classements FFV, liens vers les résultats officiels).
- **Les gens qui n'y connaissent rien** : comprendre en dix secondes qu'il est très fort
  (gros chiffres, victoires, podiums, mondiaux, « top X % », chaque terme traduit en français courant).
- **Les sponsors** : mesurer son investissement et la visibilité qu'il peut apporter
  (volume de régates et de jours sur l'eau, distances, international, nombre de concurrents affrontés),
  puis le contacter.

## Objectifs

1. Toutes les régates FFV depuis 2018 (118 résultats aujourd'hui), plus les régates ajoutées à la main
   (hors FFV ou avant 2018), sans action manuelle pour les nouvelles régates FFV.
2. Pour chaque régate : place / nombre de classés et pourcentage, niveau (grade FFV traduit),
   bateau, rôle à bord, détail des manches, dates, lieu sur une carte, météo du ou des jours,
   club organisateur, liens FFV (compétition, résultats), site de la régate et avis de course quand ils existent,
   participations précédentes à la même régate.
3. Vue carrière : chiffres clés, meilleurs résultats choisis automatiquement, progression des classements FFV
   année par année, carte de tous les plans d'eau, liste filtrable (année, bateau, niveau).
4. Une partie « qui je suis » avec photo et informations factuelles.
5. Une partie partenaires : les chiffres qui comptent pour un sponsor et un lien de contact.

## Non-objectifs

- Pas d'interface d'administration : le contenu manuel vit dans le dépôt.
- Pas de marées (données SHOM payantes), pas de photos automatiques, pas de traces GPS (v1).
- Pas de classements complets ni de noms d'autres coureurs ou équipiers : seulement la ligne d'Arthur,
  avec un lien vers le classement officiel.

## Anti-objectifs (échec même si « ça marche »)

- **Afficher quelque chose qu'Arthur n'a pas fait** : aucun objectif, projet ou ambition
  (pas de « devenir tacticien sur TP52 »), aucun chiffre gonflé ou arrondi à son avantage.
  Toute statistique doit pouvoir être recalculée à partir des données affichées.
- Un site cassé ou vide quand la FFV est en panne ou change son API.
- Publier des données personnelles inutiles : date de naissance, photo de licence FFV, numéro de licence mis en avant.
- Surcharger les serveurs de la FFV ou d'Open-Meteo.

## Contraintes

- Rust, même famille que hub/links/clock : binaire unique axum, image distroless, `read_only`, `cap_drop: ALL`.
- Style du portfolio : papier `#f9f6ee`, encre `#1e252b`, bleu `#2447d8`, corail `#f28f70`, menthe `#dcebe2`,
  jaune `#e7ec7b`, brume `#dfe7f7` ; DM Sans, DM Mono, Space Grotesk (polices embarquées, reprises de clock) ;
  angles droits, libellés DM Mono en capitales, barre d'accent bleue. Mode clair et sombre.
- Français partout, vocabulaire de voile toujours expliqué au moins une fois.
- Déploiement : LXC docker (2 cœurs, 2 Go) → **l'image se construit sur le PC** puis `docker save | docker load`
  (la compilation release dans le LXC sature pve0).
- Adresse `regates.arthurp.fr`, port publié `8086`, dépôt public `arthur-pbty/regates`.

## Approches envisagées

| | Approche | Verdict |
|---|---|---|
| **A** | Un binaire qui sert les pages **et** relance la collecte chaque semaine, données gardées dans un volume | **Retenue** par Arthur : entièrement automatique, le site survit aux pannes de la FFV |
| B | Pages calculées à chaque visite depuis une base SQLite alimentée chaque semaine | Plus de pièces pour un contenu qui change une fois par semaine |
| C | Collecte sur le PC ou dans GitHub, données dans le dépôt, reconstruction de l'image | Plus automatique : il faudrait redéployer après chaque régate |

## Sources de données (vérifiées le 6 décembre 2026)

API JSON publique de `regates.ffvoile.fr` (sans connexion ; les URL finissent par `/`, sinon redirection 308) :

| Point d'accès | Contenu utile |
|---|---|
| `/api/licencies/1443697B/annees-pratique/` | Années disponibles (2018 → 2026) |
| `/api/licencies/1443697B/resultats/?annee=Y` | Une entrée par épreuve : `competitionId`, `epreuveId`, `resultatId`, `competitionNom`, dates, `grade`, `niveau {code, nom}`, `bateau {code, nom, pratique}`, `clubOrganisateur {code, nom}`, `place` (chaîne), `nbClasses`, `nbPoints`, `noVoile` |
| `/api/licencies/1443697B/resultats-details-points/?annee=Y` | Même chose + points de classement FFV par épreuve |
| `/api/licencies/1443697B/classements/?annee=Y` | Classements de l'année : national, régional par pratique, par classe (place, nb classés, points) |
| `/api/licencies/1443697B/statistiques-competitions/?annee=Y` | Bateaux pratiqués, nombre de compétitions |
| `/api/competitions/{competitionId}/` | `planDEau`, `acces`, `club {nom, adresse}`, `siteInscription`, `siteAvisDeCourse`, `infos`, `grades`, `formats` |
| `/api/epreuves/{epreuveId}/resultats/` | Classement complet de l'épreuve : on n'en garde **que** la ligne qui contient la licence d'Arthur (place, points, manches, nom du bateau, **rôle à bord** skipper/équipier) |

Pages publiques pour les liens : `https://regates.ffvoile.fr/competitions/{id}/`,
`/epreuves/{id}/resultats/`, `/clubs/{code}/`, `/profil/1443697B/`.

Autres sources :
- **Lieu** : géocodage du plan d'eau et de l'adresse du club (Nominatim/OpenStreetMap, et la Base Adresse Nationale
  `api-adresse.data.gouv.fr` pour les adresses françaises). Un fichier de corrections dans le dépôt a toujours le dernier mot.
- **Météo** : Open-Meteo, archive historique (`archive-api.open-meteo.com/v1/archive`), vent en nœuds :
  vent moyen, rafales, direction, température, heure par heure. Hauteur de vagues via l'API marine d'Open-Meteo
  quand la date et le lieu sont couverts, sinon on ne l'affiche pas.
- **Fond de carte** : tuiles OpenStreetMap avec attribution.

## Ce que le site affiche

### Accueil (une page longue, comme le portfolio)

1. **Qui je suis** : photo (fournie par Arthur), nom, club (CV Cazaux Lac), ligue, bateaux pratiqués,
   rôles tenus à bord (calculés : skipper / équipier). Une phrase d'accroche **générée à partir des chiffres**
   (ex. « 118 régates depuis 2018 sur 9 bateaux différents »), aucune phrase d'intention.
2. **Chiffres clés** (gros, lisibles par un non-initié) : régates, victoires, podiums, compétitions internationales,
   jours sur l'eau, concurrents affrontés au total.
3. **Meilleurs résultats** : sélection automatique (niveau de la compétition d'abord, puis place relative),
   chaque carte dit en clair « 1er sur 15 bateaux · Championnat de France · Rade de Brest · 2026 ».
4. **Progression** : classement national FFV par année (graphique SVG généré côté serveur) + meilleur classement par bateau.
5. **Carte de tous les plans d'eau**, avec la distance totale parcourue pour courir.
6. **Toutes les régates** : liste filtrable (année, bateau, niveau), chaque ligne mène à sa page.
7. **Partenaires** : les chiffres utiles à un sponsor (régates et jours sur l'eau par an, régions et pays,
   international, bateaux, nombre de concurrents), lien vers `contact.arthurp.fr` et vers la section Partenariats du portfolio.

### Page d'une régate (`/regates/<année>-<slug>/`)

Nom, dates, niveau traduit, bateau, rôle, place / classés + pourcentage, points, manches (avec codes DSQ, DNC…
expliqués au survol), carte du lieu, météo de chaque jour (vent moyen, rafales, direction en rose des vents, température,
vagues si disponibles), club organisateur, liens FFV / site de la régate / avis de course,
participations précédentes à la même régate.

### Traduction du niveau

Le grade FFV est affiché avec une étiquette en clair, construite à partir de `niveau.nom` fourni par l'API
et d'une table grade → libellé (à vérifier dans le règlement FFV pendant l'implémentation) :
international, championnat de France / national, interligue, ligue, départemental, club.
La table vit dans le code avec des tests.

## Contenu manuel (dans le dépôt)

- `content/photo.jpg` : photo d'Arthur.
- `content/profil.toml` : faits non fournis par la FFV (liens réseaux, texte alternatif de la photo). Pas de texte d'intention.
- `content/regates-manuelles.toml` : régates hors FFV ou avant 2018 (nom, dates, lieu, bateau, place, nombre de classés,
  niveau, lien source facultatif), traitées comme les autres et marquées « source : saisie manuelle ».
- `content/lieux.toml` : corrections de coordonnées par compétition.
- `content/alias.toml` : rapprochement manuel de régates de même nom écrites différemment selon les années.

## Collecte et fonctionnement

- Au démarrage : si le volume `/data` est vide, collecte complète ; sinon le site sert immédiatement les dernières données.
- Puis une collecte par semaine (lundi tôt le matin). On ne réinterroge que l'année en cours et l'année précédente ;
  une régate terminée, sa compétition, son lieu et sa météo ne sont jamais redemandés (cache dans `/data`).
- Politesse : une requête par seconde au plus vers chaque service, `User-Agent` neutre décrivant le site, sans données personnelles.
- Si une collecte échoue, on garde les données précédentes ; `/healthz` indique la date de la dernière collecte réussie
  et passe en erreur au-delà de 15 jours (sonde Uptime Kuma).
- Les pages sont recalculées en mémoire après chaque collecte (pas de base de données).

## Précisions (choix de conception, à corriger si besoin)

- **Une entrée = une épreuve** (une ligne de résultat FFV). Une compétition où Arthur a couru deux épreuves
  donne deux entrées ; les deux parties d'un championnat (ex. « Part 1 » / « Part 2 ») restent séparées.
- **Victoires et podiums** comptent toutes les épreuves, quel que soit le niveau ; à côté, la répartition
  par niveau (« dont 3 en championnat de France ») évite de mettre une régate de club sur le même plan qu'un championnat.
- **Jours sur l'eau** = somme des jours de chaque épreuve (date de fin − date de début + 1), en dédoublonnant
  les jours communs à deux épreuves d'une même compétition.
- **Distance** = aller-retour à vol d'oiseau entre Cazaux et chaque lieu, libellée comme telle.
- **Pourcentage** = place / nombre de classés, affiché « top X % » seulement quand il est flatteur et exact (≤ 50 %).
- **Sans photo** fournie, un bloc avec les initiales en attendant ; la photo de licence FFV n'est jamais utilisée.
- Les liens réseaux du profil reprennent ceux de `links.arthurp.fr` (sans TikTok).

## Ce qui reste au choix du développeur

Bibliothèques Rust (client HTTP, gabarits), format exact du cache, découpage des modules, algorithme de rapprochement
des noms de régates, mise en page détaillée dans le respect du style du portfolio.

## Suite prévue (hors de ce document)

Relier tous les sites d'Arthur entre eux (hub, portfolio, links, contact, clock, regates), y compris le bouton
« Voir l'historique des régates » du portfolio, dans un second chantier.
