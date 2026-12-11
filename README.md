# SailStats

[sailstats.arthurp.fr](https://sailstats.arthurp.fr) : le parcours en régate de chaque licencié FFVoile, toutes classes confondues.
On retrouve son profil par numéro de licence, URL de profil FFVoile ou nom ; SailStats récupère ses résultats publics
et génère un tableau de bord (statistiques, classes, championnats, carte des plans d'eau, progression),
un Wrapped de saison ou de carrière et une image story 1080×1920 à partager.

Un binaire Rust (axum, maud) ; données dans SQLite (`/data/sailstats.db`). La collecte interroge l'API publique de la
FFVoile à une requête par seconde au plus, et OpenStreetMap (Nominatim) pour situer les plans d'eau.

```bash
cargo test
BIND_ADDR=127.0.0.1:8088 DATA_DIR=data cargo run   # http://127.0.0.1:8088
docker compose up -d --build                        # port 8088
```

- `COLLECTE=0` désactive la collecte.
- `/data/exclus.txt` : une licence par ligne, profils retirés à la demande (lu au démarrage).
- `/healthz` : `200 ok`, ou `503` si la base ne répond pas ou si la FFVoile est injoignable depuis plus de 24 h.

Polices : DM Sans, DM Mono, Space Grotesk (SIL Open Font License, voir `assets/fonts/LICENSE-FONTS.txt`),
aussi en TTF dans `fonts-ttf/` pour le rendu des stories. Conception et plan dans `docs/superpowers/`.
