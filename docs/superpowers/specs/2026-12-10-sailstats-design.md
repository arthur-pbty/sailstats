# SailStats — conception

Date : 10 décembre 2026 · Statut : en attente de validation

## Intention

SailStats rend le parcours en régate de **n'importe quel licencié FFVoile** accessible, visuel et amusant à partager.
Le régatier retrouve son profil, obtient un tableau de bord complet de sa carrière, puis un **Wrapped de saison**
(à la Spotify) qu'il peut faire défiler et partager en story Instagram. La carrière complète a aussi son Wrapped.
L'ambition à terme est communautaire : que les régatiers partagent leurs saisons entre eux.

C'est la généralisation de [regates.arthurp.fr](https://regates.arthurp.fr) (un seul régatier, Arthur) à tous les licenciés.

## Objectifs

1. Retrouver un profil par **numéro de licence**, par **URL de profil FFVoile** ou par **nom + prénom** avec choix parmi les homonymes.
2. Afficher les statistiques demandées (générales, par classe, par compétition, géographiques, progression).
3. Générer un **Wrapped de saison** et un **Wrapped carrière** animés, terminés par une **image story 1080×1920** à télécharger ou partager.
4. Être hébergé sur le LXC docker du homelab, dans le style du portfolio, comme les autres applis.

## Non-objectifs (v1)

- Comptes utilisateurs, connexion, commentaires, classements entre régatiers, fil d'actualité.
- Régates hors FFVoile (pas de saisie manuelle comme dans regates).
- Météo des régates (présente dans regates, non demandée ici : trop de requêtes).
- Application mobile.

## Anti-objectifs (échec même si « ça marche »)

- Le site surcharge l'API FFVoile (plus de 1 requête/seconde au total) ou se fait bloquer.
- Un visiteur reste devant une page blanche plusieurs minutes sans savoir ce qui se passe.
- Une story qui a l'air cassée (polices manquantes, texte qui déborde) : c'est la vitrine du projet.
- Exposer des données personnelles au-delà des résultats sportifs (date de naissance, coordonnées).

## Contraintes

- Source unique : API publique `https://regates.ffvoile.fr/api` (non documentée, utilisée par le site FFV, chemins avec `/` final).
- Hôte : LXC docker 200 (2 vCPU, 2 Go, 20 Go). **Image construite sur le PC**, envoyée par `docker save | docker load` (comme regates).
- Rust, même pile que regates : Axum 0.8, Maud, Tokio, reqwest (rustls), binaire unique avec assets embarqués, image distroless.

## Approches envisagées

| | Approche | Bilan |
|---|---|---|
| **A (retenue)** | Pages rendues côté serveur (Axum + Maud) + un peu de JS ; collecte à la demande en tâche de fond avec progression en direct ; cache SQLite ; image story générée côté serveur (SVG → PNG avec `resvg`). | Réutilise presque tout regates ; rendu de story identique partout ; l'image sert aussi d'aperçu de lien (Open Graph). |
| B | API Axum + interface Leptos (WebAssembly). | Tout en Rust, transitions plus fluides, mais rien n'est réutilisé et compilation bien plus lourde. |
| C | Comme A, image dessinée dans le navigateur (canvas). | Plus simple, mais rendu variable (polices, iOS) et pas d'aperçu de lien. |

Arthur a choisi **A**.

## Données FFVoile (vérifié le 10 décembre 2026)

| Besoin | Endpoint |
|---|---|
| Recherche par nom | `GET /recherche/calendrier-resultats/?searchString=<texte>&limit=20` → `licencies.data[]` : nom, prénom, `noLicence`, `anneeLicence`, club, ligue |
| Identité | `GET /licencies/{n}/infos/` → nom, prénom, club, ligue, catégorie d'âge, `photoUrl`, `noWorldSailing` (+ date de naissance, **jamais conservée**) |
| Années | `GET /licencies/{n}/annees-pratique/` |
| Résultats d'une année | `GET /licencies/{n}/resultats/?annee=A` → une ligne par épreuve : compétition, dates, grade, niveau, bateau/classe, club organisateur, place, nb de classés |
| Classements annuels | `GET /licencies/{n}/classements/?annee=A` |
| Compétition | `GET /competitions/{id}/` → plan d'eau, adresse du club |
| Classement complet d'une épreuve | `GET /epreuves/{id}/resultats/` → nb de manches, détail des manches par bateau, **équipages avec numéros de licence** |

- URL de profil acceptées : `https://regates.ffvoile.fr/profil/<licence>` ; plus généralement, on extrait la première chaîne au format licence (`\d{7}[A-Z]`) de ce qui est collé.
- Le code de parsing de regates (`ffv.rs`, `niveau.rs`, découpage des manches, `lieu.rs`) est repris et généralisé (plus de licence en dur).

## Architecture

Un binaire `sailstats` :

- **Serveur web** (Axum) : pages Maud, assets embarqués (`include_dir`), `/healthz`.
- **File de collecte** : une seule tâche Tokio qui traite les demandes une par une et passe par un **limiteur global** (1 requête/s vers la FFV, 1 requête/s vers Nominatim). Plusieurs visiteurs simultanés sont mis en file ; leur page affiche leur position.
- **Stockage** SQLite (`rusqlite`, `bundled`) dans `/data/sailstats.db` :
  - `profil(licence, nom, prenom, club, ligue, cat_age, maj_le, etat)` ;
  - `entree(licence, cle, annee, json)` : une épreuve courue (même structure que `Entry` de regates, sans météo) ;
  - `epreuve(id, json)` : classement complet d'une épreuve, **partagé entre régatiers** (deux coéquipiers ou adversaires ne le téléchargent qu'une fois) ;
  - `competition(id, json)` et `lieu(cle, lat, lon, ville, pays)` : partagés également ; le lieu est mis en cache par club organisateur, puis par ville.
- **Statistiques** calculées à la volée à partir des entrées (rapide : quelques centaines de lignes par profil), pas stockées.
- **Image story** : gabarit SVG rempli côté serveur, rendu en PNG par `resvg` avec les polices du portfolio embarquées ; mise en cache sur disque par (licence, saison, date de mise à jour).

### Collecte en deux temps

1. **Rapide** (~quelques secondes à 30 s) : infos, années, résultats de chaque année. Suffit pour la plupart des stats générales, par classe, par compétition et la progression. La page s'affiche dès cette étape.
2. **Détaillée** (une à quelques minutes selon le nombre de régates) : compétitions, classements complets des épreuves, géocodage. Ajoute manches, place moyenne en manche, concurrents, rival, carte et distances. Les blocs concernés montrent « en cours… » puis se remplissent (rafraîchissement léger par interrogation toutes les 2 s, pas de WebSocket).

### Fraîcheur

- Profil déjà connu : servi immédiatement. Si la dernière mise à jour date de plus de 7 jours, une mise à jour est mise en file : seules l'année en cours et la précédente sont redemandées ; une épreuve terminée depuis plus de 7 jours est figée.
- Bouton « Mettre à jour » limité à une fois par 24 h et par profil.
- Garde-fous : au plus 10 nouvelles collectes par heure et par adresse IP ; file plafonnée (au-delà : « Beaucoup de monde, réessaie dans quelques minutes »).

## Pages

| URL | Contenu |
|---|---|
| `/` | Présentation, champ unique de recherche (licence, URL ou nom), exemples. |
| `/recherche?q=…` | Si `q` contient une licence → redirection vers le profil. Sinon, liste des licenciés trouvés : nom, prénom, club, ligue, dernière année de licence. |
| `/p/{licence}` | Tableau de bord carrière (sections ci-dessous), sélecteur de saison, boutons « Mon Wrapped {année} » et « Wrapped carrière ». |
| `/p/{licence}/saison/{annee}` | Même tableau de bord restreint à une saison. |
| `/p/{licence}/wrapped/{annee}` et `/p/{licence}/wrapped/carriere` | Le Wrapped plein écran. |
| `/p/{licence}/story/{annee\|carriere}.png` | Image 1080×1920 (aussi utilisée comme `og:image`). |
| `/p/{licence}/etat` | JSON d'avancement de la collecte (pour le rafraîchissement). |
| `/healthz` | `200 ok` si la base répond et que la dernière requête FFV réussie date de moins de 24 h (ou qu'aucune n'a été demandée), sinon `503`. |

Les pages de profil sont en `noindex` (beaucoup de licenciés sont mineurs) ; seule la page d'accueil est indexée.

## Statistiques (tableau de bord)

Définitions retenues (une « régate » = une épreuve FFV courue, ligne de `resultats`) :

**Générales** : régates, manches (somme des manches courues d'après le classement détaillé), victoires, podiums, top 5, top 10, % victoires et % podiums (sur les régates classées), classement moyen (place moyenne et aussi place relative moyenne en % de la flotte, plus juste entre petites et grandes flottes), place moyenne en manche (manches non numériques — DNF, DNS, OCS… — exclues et comptées à part), meilleur résultat (meilleure place sur le niveau le plus élevé), saisons, année la plus active, concurrents affrontés (somme des flottes) et **concurrents différents** (licences uniques dans les classements complets).

**Par classe** (bateau FFV ; les intersériées sont regroupées sous leur nom FFV) : nombre de classes, classe la plus pratiquée, régates et manches par classe, meilleure place, place moyenne et place relative moyenne, graphique comparatif.

**Par compétition** : historique complet filtrable (année, classe, niveau), nombre de championnats de France (niveaux `FP`, `FCP`, `FJ`, `FA`), d'Europe et du Monde (niveaux internationaux `IN`/`IE` dont le nom contient Europe/European/Euro ou Monde/World/Mondial — **approximatif**, signalé comme tel), podiums par catégorie de niveau (catégories de regates : International, Championnat de France, National, Interrégional, Régional, Départemental, Club), meilleures performances en championnat, régates les plus disputées (même nom d'une année à l'autre, regroupement par nom normalisé), manches par compétition.

**Géographie** : carte Leaflet de tous les lieux (bulle proportionnelle au nombre de régates), régates par plan d'eau, pays, villes et sites différents, plan d'eau le plus fréquenté, distance totale estimée (somme à vol d'oiseau entre lieux successifs, dans l'ordre chronologique ; annoncée comme une estimation).

**Progression** : régates par année, manches par année, place relative moyenne par année, victoires et podiums par année, tableau comparatif des saisons, meilleure saison (score : place relative moyenne pondérée par le niveau, au moins 3 régates), répartition des places (1er, 2e, 3e, 4–5, 6–10, au-delà).

**Bonus (ma proposition)**, rendu possible par les équipages des classements complets : **rival** (adversaire le plus souvent croisé et le bilan face à lui), **coéquipier le plus fréquent** (habitables, doubles), **jours sur l'eau**.

Graphiques : SVG générés côté serveur dans Maud (pas de bibliothèque JS de graphiques) ; seule la carte utilise du JS (Leaflet, déjà embarqué dans regates).

## Wrapped

Écrans plein écran façon stories : barre de progression en haut, avance automatique (~6 s), toucher à droite/à gauche pour avancer/reculer, pause à l'appui long, clavier ← → sur ordinateur. Fonds pleins aux couleurs du portfolio (bleu, corail, menthe, jaune, brume), gros chiffres en Space Grotesk, animations CSS (compteurs qui montent, éléments qui glissent). Un écran n'apparaît que si sa donnée existe.

Saison {année} :

1. « Ta saison {année} sur l'eau » — nom, club.
2. Régates et manches de la saison (+ comparaison avec la saison précédente : « +4 régates »).
3. Jours sur l'eau.
4. Ta classe de l'année (et les autres).
5. Ton meilleur résultat (régate, place sur combien, niveau).
6. Podiums / victoires / top 10 de la saison.
7. Le plan d'eau de l'année + kilomètres parcourus entre régates + nombre de lieux.
8. Ton rival de l'année (bilan face à face).
9. Ta progression : place relative moyenne vs saison précédente (« tu as gagné 12 % »).
10. Ton profil de régatier (archétype amusant déterminé par règles simples : « Machine à podiums », « Globe-trotter », « Marathonien des manches », « Polyvalent » — plusieurs classes, « Régulier »…).
11. Récapitulatif = aperçu de l'image story, boutons **Partager** (Web Share API avec le fichier PNG sur mobile) et **Télécharger**.

Carrière : même mécanique avec les chiffres de toute la carrière (premières régates, saisons, meilleure saison, total de kilomètres, pays, palmarès championnats).

Saison par défaut : l'année en cours si elle compte au moins une régate, sinon la précédente ; toutes les saisons sont sélectionnables.

## Image story (1080×1920)

Nom en grand, saison (ou « Carrière »), classes pratiquées, 4 à 6 chiffres marquants choisis parmi les plus impressionnants (priorité : victoires, podiums, championnats, régates, manches, km, rival), meilleur résultat, archétype, pied de page `sailstats.arthurp.fr`. Pas de photo (voir plus bas). Textes longs tronqués proprement (noms de régates, classes).

## Style

Thème du portfolio repris de regates (`assets/css/site.css`) : fond `#e5e5e1`, feuilles papier `#f9f6ee`, encre `#1e252b`, bleu `#2447d8`, corail `#f28f70`, menthe, jaune, brume ; DM Sans, DM Mono, Space Grotesk (polices déjà embarquées dans regates). Barre du haut identique au portfolio avec la marque « SAILSTATS ». Responsive mobile d'abord (le Wrapped est pensé pour le téléphone).

## Vie privée

- Ne conserver que l'identité sportive (nom, prénom, club, ligue, catégorie d'âge) et les résultats. Date de naissance et coordonnées jamais stockées ni affichées.
- Pas de photo FFV (beaucoup de mineurs) : un avatar aux initiales.
- Profils en `noindex`. Page « À propos » : source des données, et contact (contact.arthurp.fr) pour demander le retrait d'un profil ; une liste de licences exclues (`/data/exclus.txt`) est lue au démarrage.

## Hébergement

| | |
|---|---|
| URL | `sailstats.arthurp.fr` (public) |
| Conteneur | `sailstats` sur le LXC docker, port publié **8088** |
| Dossier | `/opt/sailstats/` (clone du dépôt) |
| Code | `github.com/arthur-pbty/sailstats` (public, comme les autres) |
| Données | volume `sailstats-data` → `/data` |

Intégration comme regates : bloc Caddy public, DNS local Pi-hole → `10.10.0.4`, CNAME OVH `sailstats` → `home.arthurp.fr`, sonde Uptime Kuma sur `/healthz`, fiche `programme/sailstats.md` et ligne dans le tableau de `programme/docker.md`. Chaque action extérieure est proposée à Arthur avant d'être faite.

## Tests

- Parsing : réponses JSON FFV réelles enregistrées en fixtures (dont un profil avec homonymes, une épreuve multi-manches avec DNF, un habitable avec équipage).
- Statistiques : cas construits à la main (flottes de tailles différentes, manches non numériques, régate sans place).
- Collecte : faux client HTTP (le `Fetch` de regates) pour vérifier la limitation, la reprise et le gel des épreuves terminées.
- Story : rendu PNG sans erreur avec des noms très longs ; vérification visuelle manuelle.
- Recette finale avec la licence d'Arthur (`1443697B`), comparée à regates.arthurp.fr.

## Laissé au constructeur

Découpage des modules, schéma SQL exact, règles précises des archétypes, choix des animations, formulation des textes.
