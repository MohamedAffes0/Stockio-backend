# Catalogue

[← Liste des routes](../api.md)

## `GET /categories`

`icon` est le chemin d'un fichier SVG servi par le backend (`/uploads/categories/<nom>.svg`), `null` sans icône. Un admin reçoit en plus `product_count` (produits actifs et inactifs) sur chaque catégorie.

```bash
curl "$API/categories"
```

Réponse `200` :

```json
[
  {
    "id": 1,
    "name": "alimentaire",
    "icon": "/uploads/categories/alimentaire.svg"
  },
  "…"
]
```

Réponse `200` (admin) :

```json
[
  {
    "id": 1,
    "name": "alimentaire",
    "icon": "/uploads/categories/alimentaire.svg",
    "product_count": 42
  },
  "…"
]
```

## `GET /categories/{id}`

```bash
curl "$API/categories/1"
```

Réponse `200` :

```json
{
  "id": 1,
  "name": "alimentaire",
  "icon": "/uploads/categories/alimentaire.svg"
}
```

## `POST /categories`

Formulaire `multipart/form-data` : `name`, et le fichier `icon` (facultatif). L'icône est un SVG de 64 Ko au plus (`413`), sans script (`422`).

```bash
curl -X POST "$API/categories" \
  -H "Authorization: Bearer $ADMIN" \
  -F 'name=Artisanat' \
  -F 'icon=@artisanat.svg;type=image/svg+xml'
```

Réponse `201` :

```json
{
  "id": 13,
  "name": "Artisanat",
  "icon": "/uploads/categories/<uuid>.svg"
}
```

## `PUT /categories/{id}`

Même formulaire. Un nouveau fichier `icon` remplace l'ancien (qui est supprimé) ; sans fichier, l'icône actuelle est gardée.

```bash
curl -X PUT "$API/categories/13" \
  -H "Authorization: Bearer $ADMIN" \
  -F 'name=Artisanat tunisien'
```

Réponse `200` :

```json
{
  "id": 13,
  "name": "Artisanat tunisien",
  "icon": "/uploads/categories/<uuid>.svg"
}
```

## `POST /products`

```bash
curl -X POST "$API/products" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "sku": "ART-001",
  "name": "Couffin en palmier",
  "category_id": 13,
  "brand": "Nabeul Craft",
  "description": "Tressé à la main",
  "unit_price": "45.000",
  "cost_price": "22.500",
  "is_perishable": false,
  "stock_quantity": 30,
  "reorder_point": 5,
  "supplier_lead_days": 10,
  "is_active": true,
  "cover_days": null
}'
```

Réponse `201` :

```json
{
  "id": 756,
  "sku": "ART-001",
  "name": "Couffin en palmier",
  "category_id": 13,
  "brand": "Nabeul Craft",
  "description": "Tressé à la main",
  "images": [],
  "unit_price": "45.000",
  "promo_percent": null,
  "promo_price": null,
  "promo_ends_at": null,
  "is_perishable": false,
  "in_stock": true,
  "created_at": "2026-11-29T09:50:45.273343Z",
  "cost_price": "22.500",
  "stock_quantity": 30,
  "reorder_point": 5,
  "supplier_lead_days": 10,
  "is_active": true,
  "cover_days": null
}
```

## `GET /products`

Paramètres : `q` (nom, référence, marque), `category_id`, `limit`, `offset`, et `state` (administrateur seulement : `401` sans jeton, `403` sinon) : `out_of_stock`, `low_stock` (en stock, au seuil de réapprovisionnement ou dessous), `on_promotion`, `inactive`. Les trois premiers ne portent que sur les produits actifs, comme `GET /stats/overview`.

Un administrateur reçoit en plus `cost_price`, `stock_quantity`, `reorder_point`, `supplier_lead_days`, `is_active` et `cover_days` : les jours que dure le stock au rythme de la demande prévue sur les 28 prochains jours (même calcul que `GET /forecasts`), `null` sans demande prévue. `cover_days` n'est lu que par les deux routes `GET` ; `POST` et `PUT` le renvoient à `null`.

```bash
curl "$API/products?q=couffin&limit=5"
```

Réponse `200` :

```json
{
  "items": [
    {
      "id": 756,
      "sku": "ART-001",
      "name": "Couffin en palmier",
      "category_id": 13,
      "brand": "Nabeul Craft",
      "description": "Tressé à la main",
      "images": [],
      "unit_price": "45.000",
      "promo_percent": null,
      "promo_price": null,
      "promo_ends_at": null,
      "is_perishable": false,
      "in_stock": true,
      "created_at": "2026-11-29T09:50:45.273343Z"
    }
  ],
  "total": 1
}
```

## `GET /products/counts`

Administrateur. Nombre de produits par état, quels que soient les filtres ; `all` compte aussi les inactifs.

```bash
curl "$API/products/counts" -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "all": 755,
  "out_of_stock": 6,
  "low_stock": 18,
  "on_promotion": 41,
  "inactive": 12
}
```

## `PUT /products/{id}`

`stock_quantity` est refusé ici (`422`).

```bash
curl -X PUT "$API/products/756" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "sku": "ART-001",
  "name": "Couffin en palmier",
  "category_id": 13,
  "brand": "Nabeul Craft",
  "description": "Tressé à la main",
  "unit_price": "48.000",
  "cost_price": "22.500",
  "is_perishable": false,
  "reorder_point": 5,
  "supplier_lead_days": 10,
  "is_active": true,
  "cover_days": null
}'
```

Réponse `200` :

```json
{
  "id": 756,
  "sku": "ART-001",
  "name": "Couffin en palmier",
  "category_id": 13,
  "brand": "Nabeul Craft",
  "description": "Tressé à la main",
  "images": [],
  "unit_price": "48.000",
  "promo_percent": null,
  "promo_price": null,
  "promo_ends_at": null,
  "is_perishable": false,
  "in_stock": true,
  "created_at": "2026-11-29T09:50:45.273343Z",
  "cost_price": "22.500",
  "stock_quantity": 30,
  "reorder_point": 5,
  "supplier_lead_days": 10,
  "is_active": true,
  "cover_days": null
}
```

## `POST /products/{id}/stock`

```bash
curl -X POST "$API/products/756/stock" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{"change": 20}'
```

Réponse `200` :

```json
{
  "id": 756,
  "sku": "ART-001",
  "name": "Couffin en palmier",
  "category_id": 13,
  "brand": "Nabeul Craft",
  "description": "Tressé à la main",
  "images": [],
  "unit_price": "48.000",
  "promo_percent": null,
  "promo_price": null,
  "promo_ends_at": null,
  "is_perishable": false,
  "in_stock": true,
  "created_at": "2026-11-29T09:50:45.273343Z",
  "cost_price": "22.500",
  "stock_quantity": 50,
  "reorder_point": 5,
  "supplier_lead_days": 10,
  "is_active": true,
  "cover_days": null
}
```

## `POST /products/{id}/images`

Envoi `multipart/form-data` ; répétez `-F` pour plusieurs images.

```bash
curl -X POST "$API/products/756/images" \
  -H "Authorization: Bearer $ADMIN" \
  -F 'images=@photo.png'
```

Réponse `201` :

```json
[
  "/uploads/products/f9fb87bf-fce3-4e83-8d28-1ff7abfd205d.webp"
]
```

## `GET /products/{id}/images`

```bash
curl "$API/products/756/images"
```

Réponse `200` :

```json
[
  "/uploads/products/f9fb87bf-fce3-4e83-8d28-1ff7abfd205d.webp"
]
```

## `POST /promotions`

```bash
curl -X POST "$API/promotions" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "product_id": 756,
  "discount_percent": "15",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-14T12:00:00Z"
}'
```

Réponse `201` :

```json
{
  "id": 1326,
  "product_id": 756,
  "product_name": "Couffin en palmier",
  "product_sku": "ART-001",
  "product_image": "/uploads/products/f9fb87bf-fce3-4e83-8d28-1ff7abfd205d.webp",
  "unit_price": "48.000",
  "promo_price": "40.800",
  "discount_percent": "15.00",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-14T12:00:00Z",
  "is_running": true
}
```

## `GET /promotions`

Paramètres : `product_id`, `running` (booléen), `limit`, `offset`. Un admin peut aussi filtrer par `state` : `running`, `scheduled` ou `ended`.

```bash
curl "$API/promotions?state=running&limit=2" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "items": [
    {
      "id": 1326,
      "product_id": 756,
      "product_name": "Couffin en palmier",
      "product_sku": "ART-001",
      "product_image": "/uploads/products/f9fb87bf-fce3-4e83-8d28-1ff7abfd205d.webp",
      "unit_price": "48.000",
      "promo_price": "40.800",
      "discount_percent": "15.00",
      "starts_at": "2026-11-28T12:00:00Z",
      "ends_at": "2026-12-14T12:00:00Z",
      "is_running": true
    }
  ],
  "total": 1
}
```

## `GET /promotions/counts`

Administrateur. Nombre de promotions par état.

```bash
curl "$API/promotions/counts" -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "running": 41,
  "scheduled": 3,
  "ended": 1180
}
```

## `GET /promotions/{id}`

```bash
curl "$API/promotions/1326"
```

Réponse `200` :

```json
{
  "id": 1326,
  "product_id": 756,
  "product_name": "Couffin en palmier",
  "product_sku": "ART-001",
  "product_image": "/uploads/products/f9fb87bf-fce3-4e83-8d28-1ff7abfd205d.webp",
  "unit_price": "48.000",
  "promo_price": "40.800",
  "discount_percent": "15.00",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-14T12:00:00Z",
  "is_running": true
}
```

## `PUT /promotions/{id}`

```bash
curl -X PUT "$API/promotions/1326" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "product_id": 756,
  "discount_percent": "20",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-14T12:00:00Z"
}'
```

Réponse `200` :

```json
{
  "id": 1326,
  "product_id": 756,
  "product_name": "Couffin en palmier",
  "product_sku": "ART-001",
  "product_image": "/uploads/products/f9fb87bf-fce3-4e83-8d28-1ff7abfd205d.webp",
  "unit_price": "48.000",
  "promo_price": "38.400",
  "discount_percent": "20.00",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-14T12:00:00Z",
  "is_running": true
}
```

## `GET /products/{id}`

Réponse publique, avec la promotion en cours. Un admin voit en plus le prix d'achat et le stock.

```bash
curl "$API/products/756"
```

Réponse `200` :

```json
{
  "id": 756,
  "sku": "ART-001",
  "name": "Couffin en palmier",
  "category_id": 13,
  "brand": "Nabeul Craft",
  "description": "Tressé à la main",
  "images": [
    "/uploads/products/f9fb87bf-fce3-4e83-8d28-1ff7abfd205d.webp"
  ],
  "unit_price": "48.000",
  "promo_percent": "20.00",
  "promo_price": "38.400",
  "promo_ends_at": "2026-12-14T12:00:00Z",
  "is_perishable": false,
  "in_stock": true,
  "created_at": "2026-11-29T09:50:45.273343Z"
}
```

## `DELETE /products/{id}/images/{file}`

```bash
curl -X DELETE "$API/products/756/images/f9fb87bf-fce3-4e83-8d28-1ff7abfd205d.webp" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse : `204`, sans contenu.

## `DELETE /promotions/{id}`

```bash
curl -X DELETE "$API/promotions/1326" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse : `204`, sans contenu.

## `DELETE /products/{id}`

```bash
curl -X DELETE "$API/products/757" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse : `204`, sans contenu.

## `DELETE /categories/{id}`

Refusé (`409`) si la catégorie est utilisée. Son fichier d'icône est supprimé avec elle.

```bash
curl -X DELETE "$API/categories/14" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse : `204`, sans contenu.
