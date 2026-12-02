# Base de données

[← README du backend](../README.md)

```mermaid
erDiagram
    users ||--o| clients : "est"
    users ||--o| carriers : "est"
    categories ||--o{ products : "classe"
    products ||--o{ promotions : "a"
    clients ||--o| carts : "a"
    carts ||--o{ cart_items : "contient"
    clients ||--o{ orders : "passe"
    orders ||--|{ order_items : "contient"
    products ||--o{ order_items : "figure dans"
    orders ||--o{ transactions : "payée par"
    orders ||--o| deliveries : "livrée par"
    carriers ||--o{ deliveries : "effectue"
    coupons ||--o{ orders : "utilisé dans"
    clients ||--o{ reviews : "écrit"
    products ||--o{ reviews : "reçoit"
    products ||--o{ demand_forecasts : "prévision"
```

| Table | Contenu |
|---|---|
| `users`, `clients`, `carriers` | comptes ; `clients` et `carriers` complètent `users` |
| `client_interests` | catégories préférées d'un client |
| `categories`, `products` | catalogue ; les adresses des images sont dans `products.images` |
| `promotions`, `coupons` | remises ; un coupon avec `client_id` est personnel |
| `carts`, `cart_items` | un panier par client |
| `orders`, `order_items`, `transactions` | commandes et paiements |
| `deliveries`, `reviews` | livraisons et notes |
| `demand_forecasts`, `alerts` | écrites par le service ML |
| `calendar_days` | calendrier tunisien (fêtes, Ramadan, soldes) pour le ML |

- **Montants** : `NUMERIC` à 3 décimales, jamais de nombres flottants.
- **Gouvernorats** : type `ENUM` avec les accents (`Béja`, `Gabès`, …).
- **Consentement** : le profil d'un client n'est envoyé au ML que si `consent_profiling` est vrai.
- **Migrations** : `0001_init.sql` est appliquée au démarrage. Un changement de schéma se fait dans ses `CREATE TABLE` ; une base existante doit alors être modifiée à la main, et la ligne retirée de `_sqlx_migrations`.
