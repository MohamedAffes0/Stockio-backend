# Architecture et structure

[← README du backend](../README.md)

```mermaid
flowchart LR
    C[Client web] -->|HTTP / JSON| B[Backend Rust<br/>Axum :3000]
    B -->|SQLx| D[(PostgreSQL)]
    B -->|images WebP| F[Dossier uploads/]
    B -->|HTTP interne| M[Service ML<br/>FastAPI :8000]
    M -->|prévisions, alertes| D
```

- Le backend est **propriétaire de la base** : il crée les tables au démarrage.
- Le service ML (dépôt `Stockio-ml`) partage cette base. Il n'a pas d'authentification : seul le backend doit pouvoir le joindre.
- Le serveur est asynchrone (Tokio). Les calculs lourds (Argon2, compression d'images) passent par `spawn_blocking` pour ne pas bloquer les autres requêtes.

Parcours d'une requête :

```
requête → route (routes/mod.rs) → handler (*_routes.rs) → SQL (repository.rs) → réponse JSON
                                   └ vérifie le jeton, le rôle et les champs
```

L'état partagé entre les handlers (`AppState`) contient : le pool PostgreSQL (10 connexions), le service JWT, le stockage, les règles de livraison, le client ML et le limiteur de connexion.

## Structure du code

```
Stockio-backend/
├── migrations/        schéma SQL, intégré au binaire
└── src/
    ├── main.rs        initialisation uniquement
    ├── server/        état, pool, création du premier admin
    ├── routes/        montage de toutes les routes, OpenAPI
    ├── errors.rs      erreurs internes → codes HTTP
    ├── auth/  users/  clients/  carriers/
    ├── categories/  products/  promotions/  reviews/
    ├── cart/  orders/  coupons/  deliveries/
    ├── alerts/  forecasts/  recommendations/  stats/
    ├── ml/            client HTTP du service ML
    ├── storage/       réception, compression et écriture des images
    └── api_tests/     tests des routes
```

Chaque dossier métier suit le même découpage (selon ses besoins) :

| Fichier | Contenu |
|---|---|
| `models.rs` | données lues en base |
| `dtos.rs` | corps des requêtes et des réponses |
| `*_routes.rs` | handlers HTTP |
| `repository.rs` | requêtes SQL |
| `validation.rs` | contrôle des champs |
