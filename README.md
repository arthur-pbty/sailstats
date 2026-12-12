# SailStats

[sailstats.arthurp.fr](https://sailstats.arthurp.fr) : le parcours en régate de chaque licencié FFVoile, toutes classes confondues. On retrouve son profil par numéro de licence, adresse de profil FFVoile ou nom ; SailStats récupère ses résultats publics et en tire un tableau de bord et un Wrapped à partager.

## Fonctionnalités

- Tableau de bord : statistiques générales, classes, palmarès (championnats de France, d'Europe et du Monde), carte des plans d'eau, rivaux et coéquipiers, progression saison après saison.
- Recherche par nom avec choix parmi les homonymes (club et ligue affichés).
- Wrapped de saison ou de carrière et story 1080×1920 générée côté serveur.
- Collecte en file d'attente avec suivi en direct, à une requête par seconde au plus vers la FFVoile ; les lieux sont situés avec OpenStreetMap (Nominatim). Un profil est mis à jour quand il a plus de 7 jours.
- Seuls les résultats sportifs publics sont utilisés. Les pages de profil ne sont pas référencées. Site non affilié à la FFVoile.

## Langues

Le français est à la racine, l'anglais sous `/en/` : toutes les pages (accueil, recherche, profils `/en/p/<licence>`, Wrapped, stories, À propos, `/en/legal-notice`, `/en/privacy`) existent dans les deux langues. Un middleware retire le préfixe `/en` avant le routage et fixe la langue de la requête (`src/langue.rs`) ; les gabarits appellent `t("français", "english")`. Nombres, dates et ordinaux suivent la langue ; les noms d'épreuves, de clubs et de classes restent ceux publiés par la FFVoile ; les stories sont mises en cache séparément pour chaque langue. Chaque page indique ses deux versions (`hreflang`), envoie `Content-Language` et propose un bouton FR/EN ; un bandeau suggère l'autre langue selon le navigateur, sans redirection (`lang-hint-dismissed` dans le stockage local).

## Organisation

- `src/` : serveur Axum (`web/`), gabarits Maud, collecte FFVoile (`collecte.rs`, `ffv.rs`), lieux (`lieu.rs`), base SQLite (`db.rs`), statistiques (`stats/`), story (`story.rs`, rendu SVG → PNG), langue (`langue.rs`).
- `assets/` : CSS, JavaScript, Leaflet, polices et images de partage, embarqués dans le binaire. `fonts-ttf/` : les mêmes polices en TTF pour le rendu des stories.
- `tests/` : collecte, base, analyse FFVoile, statistiques, story, pages, Wrapped et langues (avec fixtures).
- `docs/superpowers/` : conception et plans.

## Configuration

| Variable | Rôle |
| --- | --- |
| `DATA_DIR` | dossier de la base `sailstats.db` et des stories (défaut `/data`) |
| `COLLECTE` | `0` pour désactiver la collecte |
| `BIND_ADDR` | adresse d'écoute |

`/data/exclus.txt` liste les licences retirées à la demande (une par ligne, lu au démarrage). `/healthz` répond `200 ok`, ou `503` si la base ne répond pas ou si la FFVoile est injoignable depuis plus de 24 h.

## Développer

```bash
BIND_ADDR=127.0.0.1:8088 DATA_DIR=data cargo run   # http://127.0.0.1:8088
cargo test
```

## Déployer

```bash
docker compose up -d --build   # port 8088
```

## Polices

DM Sans, DM Mono et Space Grotesk, sous licence SIL Open Font License (voir `assets/fonts/LICENSE-FONTS.txt`).
