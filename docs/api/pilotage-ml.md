# Statistiques, alertes, prévisions et suggestions

[← Liste des routes](../api.md)

## `GET /stats/overview`

```bash
curl "$API/stats/overview" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "from": "2026-10-31",
  "to": "2026-11-29",
  "orders": {
    "total": 2,
    "pending": 0,
    "confirmed": 0,
    "shipped": 0,
    "delivered": 1,
    "cancelled": 1,
    "returned": 0,
    "sales": "74.584",
    "average_order": "74.584"
  },
  "new_clients": 1,
  "current": {
    "pending_orders": 12,
    "orders_to_process": 52,
    "deliveries_in_progress": 300,
    "out_of_stock": 23,
    "low_stock": 137,
    "open_stock_alerts": 0,
    "open_delay_alerts": 0
  }
}
```

## `GET /stats/sales`

```bash
curl "$API/stats/sales?from=2026-11-23&to=2026-11-29" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "from": "2026-11-23",
  "to": "2026-11-29",
  "items": [
    {
      "day": "2026-11-23",
      "orders": 0,
      "sales": "0"
    },
    "…"
  ]
}
```

## `GET /stats/top-products`

```bash
curl "$API/stats/top-products?limit=3" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "from": "2026-10-31",
  "to": "2026-11-29",
  "items": [
    {
      "product_id": 756,
      "sku": "ART-001",
      "name": "Couffin en palmier",
      "units": 2,
      "sales": "76.800"
    }
  ]
}
```

## `POST /forecasts/refresh`

Le calcul continue en arrière-plan.

```bash
curl -X POST "$API/forecasts/refresh" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse : `202`, sans contenu.

## `GET /forecasts/status`

```bash
curl "$API/forecasts/status" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "running": true,
  "model": "demand-20261128-28j",
  "forecast_to": "2026-12-26"
}
```

## `GET /forecasts`

Paramètres : `from`, `days`, `category_id`, `limit`, `offset` et `sort` :
`cover_asc` (couverture la plus courte d'abord, par défaut), `cover_desc` ou
`demand_desc` (plus forte demande prévue). Les produits sans demande viennent en
dernier.

```bash
curl "$API/forecasts?days=7&limit=2" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "from": "2026-11-29",
  "days": 7,
  "last_forecast_date": "2026-12-27",
  "model_version": "demand-20261129-28j",
  "items": [
    {
      "product_id": 154,
      "sku": "FRA-0154",
      "name": "Viande d'agneau Zaghouan Frais 2 kg",
      "stock_quantity": 0,
      "supplier_lead_days": 1,
      "predicted_total": 2.62,
      "mean_daily": 0.44,
      "cover_days": 0.0
    },
    "…"
  ],
  "total": 756
}
```

## `GET /products/{id}/forecast`

```bash
curl "$API/products/1/forecast?days=3" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "product_id": 1,
  "from": "2026-11-29",
  "days": 3,
  "items": [
    {
      "target_date": "2026-11-30",
      "predicted_qty": 0.79122925,
      "model_version": "demand-20261130-28j",
      "generated_at": "2026-11-29T09:50:47.100864Z"
    },
    "…"
  ]
}
```

## `POST /alerts/refresh`

```bash
curl -X POST "$API/alerts/refresh" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse : `202`, sans contenu.

## `GET /alerts`

Paramètres : `type`, `severity`, `status` (`open` par défaut), `product_id` (les alertes d'un produit), `limit`, `offset`.

```bash
curl "$API/alerts?type=stockout_risk&limit=2" \
  -H "Authorization: Bearer $ADMIN"
```

`product` décrit l'état **actuel** du produit : `mean_daily` est la demande
journalière prévue (`null` sans prévision), `cover_days` la durée du stock à ce
rythme, `suggested_quantity` la quantité à commander (même règle que le service
ML : délai fournisseur + 14 jours de demande, moins le stock ; `null` si le
stock couvre le délai). Pour une alerte de retard, `product` vaut `null` et
`delivery` contient `governorate`, `carrier_name`, `status`, `promised_at` et
`distance_km`.

Réponse `200` :

```json
{
  "items": [
    {
      "id": 163,
      "alert_type": "stockout_risk",
      "entity_type": "product",
      "entity_id": 743,
      "entity_name": "Pansements Nature Plus lot de 3",
      "severity": "critical",
      "message": "Stock épuisé (Pansements Nature Plus lot de 3). Commander 3 unités recommandé.",
      "created_at": "2026-11-29T09:50:47.434473Z",
      "resolved_at": null,
      "product": {
        "sku": "SAN-0743",
        "stock_quantity": 0,
        "supplier_lead_days": 9,
        "reorder_point": 5,
        "mean_daily": 0.12,
        "cover_days": 0.0,
        "suggested_quantity": 3
      },
      "delivery": null
    },
    "…"
  ],
  "total": 76
}
```

## `PUT /alerts/{id}/resolve`

```bash
curl -X PUT "$API/alerts/163/resolve" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "id": 163,
  "alert_type": "stockout_risk",
  "entity_type": "product",
  "entity_id": 743,
  "entity_name": "Pansements Nature Plus lot de 3",
  "severity": "critical",
  "message": "Stock épuisé (Pansements Nature Plus lot de 3). Commander 3 unités recommandé.",
  "created_at": "2026-11-29T09:50:47.434473Z",
  "resolved_at": "2026-11-29T09:50:50.656076Z",
  "product": { "…": "…" },
  "delivery": null
}
```

## `GET /coupons/candidates`

```bash
curl "$API/coupons/candidates?k=2&discount_percent=15&min_order_amount=50" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "model_version": "coupon-20261128",
  "known_offer": true,
  "items": [
    {
      "client_id": 5871,
      "full_name": "Amine Chaabane",
      "email": "amine.chaabane.5871@stockio.test",
      "has_open_coupon": false,
      "uplift_score": 0.5761,
      "p_treated": 0.6007,
      "p_control": 0.0246,
      "recency_days": 258
    },
    "…"
  ]
}
```

## `POST /coupons/campaigns`

```bash
curl -X POST "$API/coupons/campaigns" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "client_ids": [
    5871,
    556
  ],
  "code_prefix": "RETOUR",
  "discount_percent": "15",
  "min_order_amount": "50",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-13T12:00:00Z"
}'
```

Réponse `201` :

```json
{
  "created": 2,
  "coupons": [
    {
      "id": 4404,
      "code": "RETOUR-556",
      "discount_percent": "15.00",
      "min_order_amount": "50.000",
      "starts_at": "2026-11-28T12:00:00Z",
      "ends_at": "2026-12-13T12:00:00Z",
      "client_id": 556,
      "is_running": true,
      "times_used": 0
    },
    "…"
  ]
}
```

## `GET /recommendations`

Sans jeton : suggestions générales.

```bash
curl "$API/recommendations?k=2" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse `200` :

```json
{
  "mode": "history",
  "items": [
    {
      "product": {
        "id": 72,
        "sku": "ALI-0072",
        "name": "Confiture Carthage Select 2 kg",
        "category_id": 1,
        "brand": "Carthage Select",
        "description": "Confiture Carthage Select 2 kg. Confiture de la marque Carthage Select. Une sélection haut de gamme. Un produit d'épicerie pour les repas de tous les jours.",
        "images": [],
        "unit_price": "11.550",
        "promo_percent": null,
        "promo_price": null,
        "promo_ends_at": null,
        "is_perishable": false,
        "in_stock": true,
        "created_at": "2022-08-18T23:00:00Z"
      },
      "already_bought": true,
      "related_to_product_id": null
    },
    "…"
  ]
}
```

## `GET /cart/recommendations`

```bash
curl "$API/cart/recommendations?k=2" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse `200` :

```json
{
  "mode": "history",
  "items": [
    {
      "product": {
        "id": 23,
        "sku": "ALI-0023",
        "name": "Huile végétale Dar Zitouna 50 cl",
        "category_id": 1,
        "brand": "Dar Zitouna",
        "description": "Huile végétale Dar Zitouna 50 cl. Huile végétale de la marque Dar Zitouna. Un bon rapport qualité-prix. Un produit d'épicerie pour les repas de tous les jours.",
        "images": [],
        "unit_price": "2.150",
        "promo_percent": null,
        "promo_price": null,
        "promo_ends_at": null,
        "is_perishable": false,
        "in_stock": true,
        "created_at": "2022-08-18T23:00:00Z"
      },
      "already_bought": true,
      "related_to_product_id": 1
    },
    "…"
  ]
}
```
