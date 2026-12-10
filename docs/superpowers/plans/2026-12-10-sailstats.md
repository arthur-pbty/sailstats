# SailStats — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** site public `sailstats.arthurp.fr` : recherche d'un licencié FFVoile, tableau de bord de carrière, Wrapped de saison et de carrière, image story 1080×1920.

**Architecture:** binaire Rust unique (Axum + Maud) ; une tâche de collecte unique, limitée à 1 req/s vers la FFV et 1 req/s vers Nominatim, remplit une base SQLite ; statistiques calculées à la volée ; story SVG → PNG par `resvg`.

**Tech Stack:** Rust 2021, axum 0.8, tokio, maud 0.27, reqwest 0.12 (rustls), rusqlite (bundled), resvg, include_dir, serde/serde_json, chrono, Leaflet (embarqué).

**Spec:** `docs/superpowers/specs/2026-12-10-sailstats-design.md`

**Référence de code :** dépôt `github.com/arthur-pbty/regates` (`src/ffv.rs`, `src/niveau.rs`, `src/lieu.rs`, `src/http.rs`, `assets/`, `Dockerfile`) — à copier et généraliser, licence jamais en dur.

## Global Constraints

- API : `https://regates.ffvoile.fr/api`, chemins terminés par `/` ; au plus **1 requête/s au total** vers la FFV et 1 req/s vers Nominatim (User-Agent générique `sailstats (sailstats.arthurp.fr)`).
- Format licence : `\d{7}[A-Z]` (ex. `1443697B`).
- Jamais stocker ni afficher : date de naissance, coordonnées, photo.
- Pages `/p/...` : `<meta name="robots" content="noindex">`.
- Écoute `BIND_ADDR` (défaut `0.0.0.0:8080`), données `DATA_DIR` (défaut `/data`), `COLLECTE=0` désactive les appels réseau.
- Textes de l'interface en français.
- Thème : couleurs, polices et barre du haut de `regates/assets/css/site.css`.

## Review Focus

1. Licence inexistante ou sans aucune régate → page « Aucun résultat FFVoile pour cette licence », pas d'erreur 500 ni de collecte infinie (test en Task 5 et Task 9).
2. Recherche avec accents/majuscules/espaces (« Puechberty  arthur », « Éloïse ») → requête FFV normalisée, homonymes listés (test en Task 3).
3. Manches non numériques (`DNF`, `(DNS)`, `UFD`, `12.0`, vide) → exclues de la moyenne, comptées à part (test en Task 4).
4. API FFV en panne ou 429 au milieu d'une collecte → les données déjà collectées restent affichées, état « échec, nouvel essai plus tard », reprise sans tout refaire (test en Task 5).
5. Nom de régate ou de classe très long dans la story → texte tronqué avec « … », jamais hors cadre (test en Task 8).

---

### Task 1: Squelette, thème et santé

**Files:**
- Create: `Cargo.toml`, `src/main.rs`, `src/lib.rs`, `src/web/mod.rs`, `src/web/layout.rs`, `src/assets.rs`, `assets/` (copie de regates : css, fonts, vendor/leaflet), `tests/web.rs`, `.gitignore`, `README.md`

**Interfaces:**
- Produces: `pub fn app(etat: AppState) -> axum::Router` ; `pub struct AppState { pub db: Db, pub file: FileCollecte, pub config: Config }` (champs ajoutés au fil des tâches) ; `layout::page(titre: &str, noindex: bool, corps: Markup) -> Markup`.

- [ ] Test `accueil_repond` : `GET /` → 200, corps contient `SAILSTATS` et un `<form action="/recherche">`. Test `assets_servis` : `GET /assets/css/site.css` → 200 `text/css`.
- [ ] Lancer `cargo test` → échec attendu.
- [ ] Implémenter le routeur, le gabarit (barre du haut du portfolio, marque `SAIL<b>STATS</b>`), la page d'accueil (champ unique, exemples : licence, URL, nom), service des assets embarqués (repris de regates `assets.rs`).
- [ ] `cargo test` → vert.
- [ ] `git init`, commit `squelette : page d'accueil, thème du portfolio`.

### Task 2: Base SQLite

**Files:** Create `src/db.rs`, `tests/db.rs`

**Interfaces:**
- Produces: `Db::ouvrir(chemin: &Path) -> Result<Db>` (crée le schéma), `Db::memoire() -> Db` ; méthodes synchrones derrière `Arc<Mutex<Connection>>` :
  `profil(&str) -> Option<Profil>`, `ecrire_profil(&Profil)`, `entrees(&str) -> Vec<Entry>`, `remplacer_entrees_annee(licence, annee, &[Entry])`, `json_cache(table: Table, id: u64) -> Option<String>`, `ecrire_json_cache(Table, id, &str)` avec `enum Table { Competition, Epreuve }`, `lieu(cle: &str) -> Option<Option<Lieu>>`, `ecrire_lieu(cle, Option<&Lieu>)`.
- `Profil { licence, nom, prenom, club: Option<String>, ligue: Option<String>, cat_age: Option<String>, maj_le: Option<DateTime<Utc>>, etat: EtatCollecte }` ; `enum EtatCollecte { Jamais, EnFile, Rapide, Detail { faits: u32, total: u32 }, Pret, Echec(String), Introuvable }` (sérialisé en JSON).
- `Entry` = struct de regates `model.rs` sans `meteo`, `source`, avec en plus `pratique_code`.

- [ ] Tests : aller-retour profil ; `remplacer_entrees_annee` remplace seulement l'année donnée ; cache JSON partagé ; `lieu` distingue « inconnu » (`None`) de « cherché, introuvable » (`Some(None)`) ; réouverture d'un fichier conserve les données.
- [ ] Échec, implémentation (rusqlite `bundled`, `CREATE TABLE IF NOT EXISTS`), vert, commit `base SQLite`.

### Task 3: Client FFV et recherche

**Files:** Create `src/ffv.rs`, `src/http.rs`, `src/recherche.rs`, `tests/fixtures/*.json` (enregistrées à la main avec curl : `recherche_puechberty.json`, `infos_1443697B.json`, `annees_1443697B.json`, `resultats_1443697B_2025.json`, `competition_130099.json`, `epreuve_274527.json`, une épreuve dériveur multi-manches avec DNF), `tests/ffv.rs`

**Interfaces:**
- Produces: `trait Fetch { async fn get(&self, url: &str) -> Result<String> }` (repris de regates) ; `Limiteur::new(Duration)` + `ReqwestFetch::new(limiteur)` qui attend le limiteur avant chaque requête et traite 429/5xx comme erreur.
- `ffv::parse_recherche(&str) -> Result<Vec<Candidat>>`, `Candidat { licence, nom, prenom, club: Option<String>, ligue: Option<String>, annee_licence: Option<i32> }` ; `parse_infos(&str) -> Result<Profil>` (ignore date de naissance et photo) ; `parse_annees`, `parse_resultats(&str) -> Result<Vec<Entry>>`, `parse_competition` (repris de regates) ; `parse_epreuve(&str) -> Result<Epreuve>` avec `Epreuve { id, nb_manches: Option<u32>, lignes: Vec<LigneEpreuve> }`, `LigneEpreuve { place: Option<u32>, manches: Vec<String>, nom_bateau: Option<String>, equipage: Vec<(String /*licence*/, String /*nom complet*/)> }`.
- `recherche::analyser(q: &str) -> Requete` avec `enum Requete { Licence(String), Nom(String), Vide }` : première correspondance `\d{7}[A-Z]` (insensible à la casse, mise en majuscules) dans le texte, sinon texte nettoyé (trim, espaces multiples réduits) ; `< 2` caractères → `Vide`.

- [ ] Tests : `analyser("https://regates.ffvoile.fr/profil/1443697B")` → `Licence("1443697B")` ; `analyser(" 1443697b ")` → `Licence("1443697B")` ; `analyser("Puechberty   Arthur")` → `Nom("Puechberty Arthur")` ; `analyser("a")` → `Vide` ; `parse_recherche(fixture)` contient `1443697B` et `1479226L` ; `parse_infos` ne laisse aucune trace de `2007-04-16` dans `serde_json::to_string(&profil)` ; `parse_epreuve(274527)` : ligne place 1 avec équipage contenant `0387583H` ; épreuve multi-manches : `manches` garde les codes bruts.
- [ ] Test limiteur : 3 `get` successifs sur un faux fetch avec `Limiteur::new(100ms)` prennent ≥ 200 ms (`tokio::time::pause`).
- [ ] Échec, implémentation, vert, commit `client FFV, recherche`.

### Task 4: Statistiques

**Files:** Create `src/stats/mod.rs`, `src/stats/manches.rs`, `src/stats/categorie.rs` (repris de `niveau.rs`), `src/stats/geo.rs`, `src/stats/rival.rs`, `tests/stats.rs`

**Interfaces:**
- Consumes: `Entry`, `Epreuve` (Task 2–3), `Lieu`.
- Produces: `struct Donnees<'a> { licence: &'a str, entrees: &'a [Entry], epreuves: &'a HashMap<u64, Epreuve> }` ; `fn tableau(d: &Donnees, saison: Option<i32>) -> Tableau` où `Tableau` contient les sous-structures `Generales`, `Vec<ParClasse>`, `Competitions`, `Geo`, `Progression`, `Option<Rival>`, `Option<Coequipier>`, `Archetype` — chacune avec exactement les champs listés dans la spec, section « Statistiques ».
- `manches::place(code: &str) -> Option<u32>` : `"3"`→3, `"(3)"`→3, `"12.0"`→12, `"DNF"`, `"(DNS)"`, `"UFD"`, `""` → `None`.
- `categorie::categorie(&Entry) -> Categorie` (7 catégories de regates) ; `est_championnat_france`, `championnat_international(&Entry) -> Option<Inter>` avec `enum Inter { Europe, Monde }` (niveau `IN`/`IE` + nom contenant `europ`/`euro ` ou `monde`/`world`/`mondial`, insensible à la casse et aux accents).
- `geo::distance_km(&[(NaiveDate, Lieu)]) -> f64` : haversine entre lieux successifs triés par date.
- `rival` : adversaire = licence présente dans une autre ligne de la même épreuve, hors équipage du licencié ; rival = plus d'épreuves partagées (égalité : plus récent) ; bilan = nombre de fois devant/derrière. Coéquipier = licence de son équipage la plus fréquente.
- Archetype (premier qui s'applique) : `MachineAPodiums` (≥ 40 % podiums, ≥ 5 régates) ; `GlobeTrotter` (≥ 2 pays ou ≥ 8 lieux) ; `Marathonien` (≥ 60 manches) ; `Polyvalent` (≥ 3 classes) ; `Regulier` (sinon).
- Place relative = `(place - 1) / max(nb_classes - 1, 1)` → 0 % = premier ; meilleure saison : plus faible place relative moyenne pondérée par `poids(Categorie)` (International 3, France 2.5, National 2, Interrégional 1.5, autres 1), saisons ≥ 3 régates.

- [ ] Tests construits à la main : 4 entrées (places 1/10, 3/20, 5/5, sans place) → victoires 1, podiums 2, top5 3, top10 3, % victoires sur 3 classées = 33 ; place moyenne en manche avec `["1","(DNF)","3"]` = 2.0 et `manches_non_classees` = 1 ; `championnat_international` sur « Championnat d'Europe ILCA 6 » niveau `IN` → `Europe`, sur « Coupe internationale » → `None` ; distance Cazaux→Arcachon ≈ 13 km ±2 ; rival sur 3 épreuves synthétiques ; saison filtre bien l'année ; profil sans entrée → `Tableau` vide sans panique.
- [ ] Test fixture réelle : `tableau` sur `resultats_1443697B_2025.json` ne panique pas et compte autant de régates que de lignes.
- [ ] Échec, implémentation, vert, commit `statistiques`.

### Task 5: File de collecte

**Files:** Create `src/collecte.rs`, `src/lieu.rs` (repris de regates, cache par club puis ville, retourne aussi le pays), `tests/collecte.rs`

**Interfaces:**
- Consumes: `Db`, `Fetch`, parseurs ffv.
- Produces: `FileCollecte::demarrer(db: Db, ffv: Arc<dyn Fetch>, osm: Arc<dyn Fetch>) -> FileCollecte` ; `fn demander(&self, licence: &str, force: bool) -> Result<Position, Refus>` (`Position(u32)` place dans la file ; `enum Refus { FilePleine, TropRecent }`) ; `fn position(&self, licence) -> Option<u32>`.
- Déroulé d'une demande : infos (404 ou vide → `Introuvable`) → années → résultats par année (années < courante-1 déjà connues : sautées) → état `Rapide` → pour chaque entrée : compétition et épreuve (cache partagé ; épreuve figée si terminée depuis > 7 j) puis lieu → état `Detail{faits,total}` à chaque pas → `Pret`, `maj_le = now`. Erreur réseau : état `Echec(msg)`, données gardées, nouvel essai automatique 1 h après (une fois).
- Constantes : file max 50 ; `force` refusé si `maj_le` < 24 h ; profil servi > 7 j → `demander(…, false)` automatique.

- [ ] Tests avec un faux `Fetch` à table d'URL → fixture : collecte complète du licencié de test → état `Pret`, entrées en base, épreuve en cache ; seconde collecte du même licencié n'appelle plus `/epreuves/274527/` (compteur d'appels) ; faux fetch qui échoue après 3 appels → `Echec`, entrées de l'étape rapide conservées ; licence inconnue (404) → `Introuvable` ; 51e demande → `FilePleine` ; `force` deux fois → `TropRecent`.
- [ ] Échec, implémentation, vert, commit `file de collecte`.

### Task 6: Recherche et tableau de bord

**Files:** Create `src/web/recherche.rs`, `src/web/profil.rs`, `src/web/graphiques.rs` (SVG barres, courbe, camembert-anneau en Maud), `assets/js/profil.js` (interrogation de `/etat` toutes les 2 s puis rechargement, carte Leaflet, filtres de l'historique), `src/web/limite_ip.rs`, `tests/web.rs`

**Interfaces:**
- Routes : `GET /recherche?q=` ; `GET /p/{licence}` ; `GET /p/{licence}/saison/{annee}` ; `GET /p/{licence}/etat` → `{"etat":…, "position":…}` ; `POST /p/{licence}/maj` ; `GET /a-propos`.
- `limite_ip` : 10 nouvelles collectes / heure / IP (IP lue dans `X-Forwarded-For` premier élément, sinon socket) ; dépassement → page explicative 429.
- Profil inconnu → création `EtatCollecte::EnFile` + `demander`, page d'attente avec position. Licence dans `/data/exclus.txt` → 404 « profil retiré à la demande du licencié ».

- [ ] Tests : `/recherche?q=1443697B` → 303 vers `/p/1443697B` ; `/recherche?q=puechberty` (faux fetch) → 200 avec 3 lignes et le club ; recherche sans résultat → message « Aucun licencié trouvé » ; `/p/1443697B` sur base préremplie → 200, contient `noindex`, « Victoires », l'élément `#carte`, pas `2007-04-16` ; `/p/9999999Z` → page d'attente ; licence exclue → 404 ; 11e collecte depuis la même IP → 429.
- [ ] Échec, implémentation des sections Générales, Par classe, Compétitions, Géographie, Progression, Rival/Coéquipier dans des feuilles papier comme regates, vert, commit `recherche et tableau de bord`.

### Task 7: Wrapped

**Files:** Create `src/web/wrapped.rs`, `assets/js/wrapped.js`, `assets/css/wrapped.css`, `tests/wrapped.rs`

**Interfaces:**
- Consumes: `tableau()` (saison et carrière), `Tableau` de la saison précédente pour les comparaisons.
- Produces: `fn ecrans(t: &Tableau, precedente: Option<&Tableau>, saison: Option<i32>, profil: &Profil) -> Vec<Ecran>` ; `struct Ecran { cle: &'static str, fond: Fond, surtitre: String, chiffre: Option<String>, texte: String }` ; routes `GET /p/{licence}/wrapped/{annee}` et `/wrapped/carriere`.
- Ordre et conditions des écrans : spec section « Wrapped » (11 écrans saison ; carrière : intro, saisons + première régate, régates/manches, jours sur l'eau, classes, meilleur résultat, palmarès championnats, meilleure saison, lieux/pays/km, rival, archétype, récap). Écran absent si sa donnée manque.
- JS : barre de progression, 6 s par écran, tap droite/gauche, appui long = pause, ← →, bouton Partager via `navigator.share({files:[png]})` si `navigator.canShare`, sinon téléchargement.

- [ ] Tests : saison sans rival → pas d'écran `rival` ; saison sans saison précédente → écran régates sans comparaison ; saison 2025 du licencié de test → premier écran `intro`, dernier `recap` ; page contient `og:image` pointant vers `/p/1443697B/story/2025.png`.
- [ ] Échec, implémentation, vert, commit `wrapped`.

### Task 8: Image story

**Files:** Create `src/story.rs`, `tests/story.rs`

**Interfaces:**
- Produces: `fn svg(profil: &Profil, t: &Tableau, saison: Option<i32>) -> String` (1080×1920) ; `fn png(svg: &str) -> Result<Vec<u8>>` (resvg, `fontdb` chargée une fois avec les woff2→ttf : utiliser les TTF correspondants ajoutés dans `assets/fonts/`, car resvg ne lit pas le woff2) ; route `GET /p/{licence}/story/{annee|carriere}.png`, cache `DATA_DIR/story/{licence}-{cle}-{maj_le}.png`.
- `fn tronquer(s: &str, max: usize) -> String` : coupe au caractère (pas à l'octet) et ajoute `…`.
- Chiffres : jusqu'à 6, priorité victoires, podiums, championnats, régates, manches, km, rival (zéro → ignoré).

- [ ] Tests : PNG décodé fait 1080×1920 (crate `png` en dev) ; `tronquer("Championnat de France Espoirs Glisse Extrême", 20)` = 19 caractères + `…` ; `svg` avec un nom de 80 caractères ne contient pas plus de `max` caractères dans le `<text>` du nom ; aucun chiffre nul affiché.
- [ ] Échec, implémentation, vert, commit `image story`.
- [ ] Vérification visuelle : générer la story 2025 de `1443697B` et l'ouvrir.

### Task 9: Docker, recette et intégration

**Files:** Create `Dockerfile` (comme regates, binaire `sailstats`), `compose.yaml` (`container_name: sailstats`, `ports: "8088:8080"`, volume `sailstats-data:/data`, `restart: unless-stopped`), `docker/data/.keep`, `src/web/sante.rs`

- [ ] Test `/healthz` : base OK → 200 `ok` ; dernière requête FFV en échec depuis > 24 h → 503.
- [ ] `cargo test` complet vert, `cargo clippy -- -D warnings` propre.
- [ ] `docker build -t sailstats:local .` puis `docker run -p 8088:8080` ; recette dans le navigateur : recherche par nom, licence, URL ; collecte réelle de `1443697B` ; tableau de bord comparé à regates.arthurp.fr (nombre de régates, victoires) ; Wrapped 2026 et carrière sur mobile (375×812) ; story téléchargée.
- [ ] Commit `docker`.
- [ ] **Avec accord d'Arthur, point par point** : créer le dépôt public GitHub et pousser ; charger l'image dans le LXC 200 et `docker compose up -d --no-build` dans `/opt/sailstats` ; bloc Caddy `@sailstats` → `10.10.0.40:8088` ; DNS local Pi-hole ; CNAME OVH `sailstats` → `home.arthurp.fr` ; sonde Uptime Kuma `/healthz`.
- [ ] Documentation homelab : `programme/sailstats.md` (même plan que `regates.md`), ligne dans le tableau de `programme/docker.md`, entrées Caddy/Pi-hole ; commit dans le dépôt homelab (auteur Arthur, sans co-auteur).
