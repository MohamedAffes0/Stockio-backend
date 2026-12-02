<p align="center">
    <picture>
        <source media="(prefers-color-scheme: dark)" srcset="./docs/images/logo-dark.svg">
        <source media="(prefers-color-scheme: light)" srcset="./docs/images/logo-light.svg">
        <img src="./docs/images/logo-light.svg" width=450px>
    </picture>
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Backend-Rust-orange?logo=rust&logoColor=white">
    <img src="https://img.shields.io/badge/API-Axum-4CAF50?logo=json&logoColor=white">
    <img src="https://img.shields.io/badge/SQLx-async-blue">
    <img src="https://img.shields.io/badge/Database-PostgreSQL-336791?logo=postgresql&logoColor=white">
    <img src="https://img.shields.io/badge/Auth-JWT-000000?logo=jsonwebtokens&logoColor=white">
    <img src="https://img.shields.io/badge/Docker-ready-2496ED?logo=docker&logoColor=white">
    <img src="https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?logo=githubactions&logoColor=white">
</p>

# Backend Stockio

API REST de Stockio (e-commerce et gestion de stock pour la Tunisie), écrite en Rust avec **Axum**, **SQLx** et **PostgreSQL**.

Elle gère le catalogue, le panier, les commandes, les coupons, la livraison et le tableau de bord, et s'appuie sur un service ML (dépôt `Stockio-ml`) pour les prévisions, les alertes et les suggestions.

## Technologies

| Domaine | Technologie |
|---|---|
| Langage | [Rust](https://www.rust-lang.org) (édition 2024) |
| Serveur web | [Axum](https://github.com/tokio-rs/axum) 0.8 (routes, upload multipart), [Tokio](https://tokio.rs) (asynchrone), [tower-http](https://github.com/tower-rs/tower-http) (CORS, fichiers statiques, traces) |
| Base de données | [PostgreSQL](https://www.postgresql.org) 18, [SQLx](https://github.com/launchbadge/sqlx) (requêtes SQL, migrations intégrées au binaire, `rust_decimal` pour les montants) |
| Authentification | [jsonwebtoken](https://github.com/Keats/jsonwebtoken) (jetons JWT), [Argon2](https://github.com/RustCrypto/password-hashes) (mots de passe) |
| Images | [image](https://github.com/image-rs/image) et [webp](https://github.com/jaredforth/webp) (compression en WebP) |
| Service ML | [reqwest](https://github.com/seanmonstar/reqwest) vers le service FastAPI de `Stockio-ml` |
| Documentation de l'API | [utoipa](https://github.com/juhaku/utoipa) et Swagger UI (option `openapi`, développement seulement) |
| Journaux | [tracing](https://github.com/tokio-rs/tracing) |
| Conteneurs | Docker et Docker Compose (avec `Stockio-frontend` et `Stockio-ml`) |
| Intégration continue | GitHub Actions : format, clippy, tests, tests des routes sur PostgreSQL |

## Structure

```
Stockio-backend/
├── src/
│   ├── main.rs         démarrage
│   ├── server/         serveur, pool PostgreSQL, premier admin, fichiers /uploads
│   ├── routes/         assemblage des routes, santé, OpenAPI
│   ├── auth/ users/    connexion, jetons, comptes
│   ├── clients/        profils clients
│   ├── products/ categories/ promotions/ reviews/
│   ├── cart/ orders/ coupons/
│   ├── deliveries/ carriers/
│   ├── stats/ alerts/ forecasts/ recommendations/
│   ├── ml/             client du service ML
│   ├── storage/        compression et stockage des images
│   ├── api_tests/      tests des routes (option db-tests)
│   └── errors.rs       erreurs de l'API
├── migrations/         schéma PostgreSQL (0001_init.sql)
├── docs/               documentation
├── Dockerfile
└── .github/workflows/  intégration continue
```

Les modules métier séparent en général `dtos.rs` (échanges JSON), `models.rs` (lignes de la base), `*_routes.rs` (handlers) et `*repository.rs` (SQL).

## Documentation

| Fichier | Contenu |
|---|---|
| [Architecture et structure](docs/architecture.md) | composants, parcours d'une requête, dossiers |
| [Authentification](docs/authentification.md) | rôles, jetons, mots de passe |
| [Requêtes de l'API](docs/api.md) | routes, accès, codes de réponse, [exemple de chaque route](docs/api.md#exemples) |
| [Règles métier](docs/regles-metier.md) | commandes, prix, coupons, livraison |
| [Base de données](docs/base-de-donnees.md) | schéma et tables |
| [Stockage des images](docs/stockage.md) | compression, multithreading, cohérence |
| [Service ML](docs/service-ml.md) | comportement des appels |
| [Tests](docs/tests.md) | commandes et tests des routes |

## Démarrage

**En local** (à la racine, avec un PostgreSQL disponible) :

```bash
cp .env.example .env              # puis remplir
cargo run                         # production
cargo run --features openapi      # avec Swagger UI sur /swagger-ui
```

**Avec Docker** (depuis le dossier parent, qui contient `Stockio-backend`, `Stockio-frontend` et `Stockio-ml` avec ses modèles entraînés) :

```bash
cp .env.example .env              # puis remplir
docker compose up --build         # web :8080, API :3000, PostgreSQL :5433
```

| Variable | Rôle | Défaut |
|---|---|---|
| `DATABASE_URL` | connexion PostgreSQL | obligatoire |
| `JWT_SECRET` | signature des jetons (32 caractères minimum) | obligatoire |
| `BIND_ADDR` | adresse d'écoute | `127.0.0.1:3000` |
| `CORS_ORIGINS` | origines autorisées à appeler l'API depuis un navigateur, séparées par des virgules (l'appli Android : `http://localhost`, ou `https://localhost` avec un backend en HTTPS) | aucune |
| `ACCESS_TOKEN_EXPIRATION_MINUTES` | durée du jeton d'accès | 60 |
| `REFRESH_TOKEN_EXPIRATION_DAYS` | durée du jeton de renouvellement | 7 |
| `UPLOAD_DIR` | dossier des images | `uploads` |
| `ML_API_URL` | service ML | `http://127.0.0.1:8000` |
| `SHIPPING_FEE` | frais de livraison (TND) | 7.000 |
| `FREE_SHIPPING_THRESHOLD` | livraison gratuite à partir de | 150.000 |
| `ADMIN_EMAIL`, `ADMIN_PASSWORD`, `ADMIN_FULL_NAME` | premier admin, créé si aucun ne peut se connecter | — |

Sous Docker, la configuration vient du fichier `.env` du dossier parent. Pour charger les données d'exemple (`Stockio-ml/db/import.sql`), faites l'import **avant** de créer le premier admin, sinon les identifiants entrent en conflit.
