# Backend Stockio

API REST de Stockio (e-commerce et gestion de stock pour la Tunisie), écrite en Rust avec **Axum**, **SQLx** et **PostgreSQL**.

Elle gère le catalogue, le panier, les commandes, les coupons, la livraison et le tableau de bord, et s'appuie sur un service ML (dépôt `Stockio-ml`) pour les prévisions, les alertes et les suggestions.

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
