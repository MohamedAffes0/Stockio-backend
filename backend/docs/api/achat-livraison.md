# Achat, coupons, livraison et avis

[← Liste des routes](../api.md)

## `GET /shipping`

```bash
curl "$API/shipping"
```

Réponse `200` (la livraison est offerte à partir de `free_threshold`, remises déduites) :

```json
{
  "fee": "7.000",
  "free_threshold": "150.000"
}
```

## `PUT /cart/items/{product_id}`

```bash
curl -X PUT "$API/cart/items/756" \
  -H "Authorization: Bearer $CLIENT" \
  -H 'Content-Type: application/json' \
  -d '{"quantity": 2}'
```

Réponse `200` :

```json
{
  "items": [
    {
      "product_id": 756,
      "sku": "ART-001",
      "name": "Couffin en palmier",
      "image": "/uploads/products/5e883ea2-f6a9-4681-9bc5-26b273c38c6d.webp",
      "unit_price": "48.000",
      "quantity": 2,
      "subtotal": "96.000",
      "promo_percent": "20.00",
      "discount_amount": "19.200",
      "total": "76.800",
      "available": true
    }
  ],
  "subtotal": "96.000",
  "discount_total": "19.200",
  "total": "76.800"
}
```

## `GET /cart`

```bash
curl "$API/cart" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse `200` :

```json
{
  "items": [
    {
      "product_id": 756,
      "sku": "ART-001",
      "name": "Couffin en palmier",
      "image": "/uploads/products/5e883ea2-f6a9-4681-9bc5-26b273c38c6d.webp",
      "unit_price": "48.000",
      "quantity": 2,
      "subtotal": "96.000",
      "promo_percent": "20.00",
      "discount_amount": "19.200",
      "total": "76.800",
      "available": true
    }
  ],
  "subtotal": "96.000",
  "discount_total": "19.200",
  "total": "76.800"
}
```

## `DELETE /cart/items/{product_id}`

```bash
curl -X DELETE "$API/cart/items/756" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse : `204`, sans contenu.

## `DELETE /cart`

```bash
curl -X DELETE "$API/cart" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse : `204`, sans contenu.

## `POST /coupons`

Sans `client_id`, le coupon est public.

```bash
curl -X POST "$API/coupons" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "code": "HIVER10",
  "discount_percent": "10",
  "min_order_amount": "50",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-29T12:00:00Z"
}'
```

Réponse `201` :

```json
{
  "id": 4402,
  "code": "HIVER10",
  "discount_percent": "10.00",
  "min_order_amount": "50.000",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-29T12:00:00Z",
  "client_id": null,
  "is_running": true,
  "times_used": 0
}
```

## `GET /coupons`

```bash
curl "$API/coupons?running=true&limit=2" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "items": [
    {
      "id": 4402,
      "code": "HIVER10",
      "discount_percent": "10.00",
      "min_order_amount": "50.000",
      "starts_at": "2026-11-28T12:00:00Z",
      "ends_at": "2026-12-29T12:00:00Z",
      "client_id": null,
      "is_running": true,
      "times_used": 0
    }
  ],
  "total": 1
}
```

## `GET /coupons/{id}`

```bash
curl "$API/coupons/4402" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "id": 4402,
  "code": "HIVER10",
  "discount_percent": "10.00",
  "min_order_amount": "50.000",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-29T12:00:00Z",
  "client_id": null,
  "is_running": true,
  "times_used": 0
}
```

## `PUT /coupons/{id}`

```bash
curl -X PUT "$API/coupons/4402" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "code": "HIVER10",
  "discount_percent": "12",
  "min_order_amount": "50",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-29T12:00:00Z"
}'
```

Réponse `200` :

```json
{
  "id": 4402,
  "code": "HIVER10",
  "discount_percent": "12.00",
  "min_order_amount": "50.000",
  "starts_at": "2026-11-28T12:00:00Z",
  "ends_at": "2026-12-29T12:00:00Z",
  "client_id": null,
  "is_running": true,
  "times_used": 0
}
```

## `DELETE /coupons/{id}`

Refusé (`409`) si une commande utilise le coupon.

```bash
curl -X DELETE "$API/coupons/4403" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse : `204`, sans contenu.

## `POST /orders`

```bash
curl -X POST "$API/orders" \
  -H "Authorization: Bearer $CLIENT" \
  -H 'Content-Type: application/json' \
  -d '{
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "payment_method": "cash_on_delivery",
  "coupon_code": "HIVER10"
}'
```

Réponse `201` :

```json
{
  "id": 90698,
  "client_id": 783,
  "client_name": "Souad Bouazizi",
  "client_email": "souad.bouazizi.783@stockio.test",
  "item_count": 2,
  "status": "pending",
  "ordered_at": "2026-11-29T09:50:45.578534Z",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "subtotal": "96.000",
  "discount_total": "28.416",
  "promo_discount": "19.200",
  "coupon_discount": "9.216",
  "shipping_fee": "7.000",
  "total": "74.584",
  "coupon_code": "HIVER10",
  "payment_method": "cash_on_delivery",
  "payment_status": "pending",
  "paid_at": null,
  "items": [
    {
      "product_id": 756,
      "name": "Couffin en palmier",
      "sku": "TEST-IMG",
      "image": "/uploads/products/5e883ea2-f6a9-4681-9bc5-26b273c38c6d.webp",
      "quantity": 2,
      "unit_price": "48.000",
      "discount_amount": "19.200",
      "line_total": "76.800",
      "promo_percent": "20.00"
    }
  ],
  "delivery": null
}
```

## `GET /orders`

```bash
curl "$API/orders?limit=2" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse `200` :

```json
{
  "items": [
    {
      "id": 90698,
      "client_id": 783,
      "client_name": "Souad Bouazizi",
      "client_email": "souad.bouazizi.783@stockio.test",
      "item_count": 2,
      "status": "pending",
      "ordered_at": "2026-11-29T09:50:45.578534Z",
      "governorate": "Tunis",
      "delivery_address": "12 rue de Carthage",
      "delivery_phone": "20123456",
      "subtotal": "96.000",
      "discount_total": "28.416",
      "promo_discount": "19.200",
      "coupon_discount": "9.216",
      "shipping_fee": "7.000",
      "total": "74.584",
      "coupon_code": "HIVER10",
      "payment_method": "cash_on_delivery",
      "payment_status": "pending",
      "paid_at": null
    },
    "…"
  ],
  "total": 78
}
```

## `GET /orders/{id}`

```bash
curl "$API/orders/90698" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse `200` :

```json
{
  "id": 90698,
  "client_id": 783,
  "client_name": "Souad Bouazizi",
  "client_email": "souad.bouazizi.783@stockio.test",
  "item_count": 2,
  "status": "pending",
  "ordered_at": "2026-11-29T09:50:45.578534Z",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "subtotal": "96.000",
  "discount_total": "28.416",
  "promo_discount": "19.200",
  "coupon_discount": "9.216",
  "shipping_fee": "7.000",
  "total": "74.584",
  "coupon_code": "HIVER10",
  "payment_method": "cash_on_delivery",
  "payment_status": "pending",
  "paid_at": null,
  "items": [
    {
      "product_id": 756,
      "name": "Couffin en palmier",
      "sku": "TEST-IMG",
      "image": "/uploads/products/5e883ea2-f6a9-4681-9bc5-26b273c38c6d.webp",
      "quantity": 2,
      "unit_price": "48.000",
      "discount_amount": "19.200",
      "line_total": "76.800",
      "promo_percent": "20.00"
    }
  ],
  "delivery": null
}
```

`delivery` reste `null` tant qu'aucun livreur n'est affecté ; ensuite, il a la forme d'une réponse de `GET /deliveries/{id}`.

## `PUT /orders/{id}/status`

```bash
curl -X PUT "$API/orders/90698/status" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{"status": "confirmed"}'
```

Réponse `200` :

```json
{
  "id": 90698,
  "client_id": 783,
  "status": "confirmed",
  "ordered_at": "2026-11-29T09:50:45.578534Z",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "subtotal": "96.000",
  "discount_total": "28.416",
  "shipping_fee": "7.000",
  "total": "74.584",
  "coupon_code": "HIVER10",
  "payment_method": "cash_on_delivery",
  "payment_status": "pending",
  "items": [
    {
      "product_id": 756,
      "name": "Couffin en palmier",
      "quantity": 2,
      "unit_price": "48.000",
      "discount_amount": "19.200"
    }
  ]
}
```

## `POST /orders/{id}/cancel`

```bash
curl -X POST "$API/orders/90699/cancel" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse `200` :

```json
{
  "id": 90699,
  "client_id": 783,
  "status": "cancelled",
  "ordered_at": "2026-11-29T09:50:45.638705Z",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "subtotal": "96.000",
  "discount_total": "19.200",
  "shipping_fee": "7.000",
  "total": "83.800",
  "coupon_code": null,
  "payment_method": "card",
  "payment_status": "failed",
  "items": [
    {
      "product_id": 756,
      "name": "Couffin en palmier",
      "quantity": 2,
      "unit_price": "48.000",
      "discount_amount": "19.200"
    }
  ]
}
```

## `POST /deliveries`

```bash
curl -X POST "$API/deliveries" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "order_id": 90698,
  "carrier_id": 4,
  "promised_at": "2026-12-01T12:00:00Z",
  "distance_km": "18.5"
}'
```

Réponse `201` :

```json
{
  "id": 86704,
  "order_id": 90698,
  "carrier_id": 4,
  "carrier_company": "Trabelsi Livraison",
  "carrier_phone": null,
  "status": "assigned",
  "shipped_at": null,
  "promised_at": "2026-12-01T12:00:00Z",
  "delivered_at": null,
  "finished_at": null,
  "distance_km": "18.5",
  "delay_reason": null,
  "client_rating": null,
  "delay_alert": false,
  "client_name": "Amira Ben Salah",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "amount_to_collect": "74.584",
  "order_total": "74.584",
  "payment_method": "cash_on_delivery"
}
```

## `PUT /deliveries/{id}`

```bash
curl -X PUT "$API/deliveries/86704" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "carrier_id": 4,
  "promised_at": "2026-12-02T12:00:00Z",
  "distance_km": "18.5"
}'
```

Réponse `200` :

```json
{
  "id": 86704,
  "order_id": 90698,
  "carrier_id": 4,
  "carrier_company": "Trabelsi Livraison",
  "carrier_phone": null,
  "status": "assigned",
  "shipped_at": null,
  "promised_at": "2026-12-02T12:00:00Z",
  "delivered_at": null,
  "finished_at": null,
  "distance_km": "18.5",
  "delay_reason": null,
  "client_rating": null,
  "delay_alert": false,
  "client_name": "Amira Ben Salah",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "amount_to_collect": "74.584",
  "order_total": "74.584",
  "payment_method": "cash_on_delivery"
}
```

## `GET /deliveries`

```bash
curl "$API/deliveries?status=assigned&limit=2" \
  -H "Authorization: Bearer $CARRIER"
```

Réponse `200` :

```json
{
  "items": [
    {
      "id": 86704,
      "order_id": 90698,
      "carrier_id": 4,
      "carrier_company": "Trabelsi Livraison",
      "carrier_phone": null,
      "status": "assigned",
      "shipped_at": null,
      "promised_at": "2026-12-02T12:00:00Z",
      "delivered_at": null,
      "finished_at": null,
      "distance_km": "18.5",
      "delay_reason": null,
      "client_rating": null,
      "delay_alert": false,
      "client_name": "Amira Ben Salah",
      "governorate": "Tunis",
      "delivery_address": "12 rue de Carthage",
      "delivery_phone": "20123456",
      "amount_to_collect": "74.584",
      "order_total": "74.584",
      "payment_method": "cash_on_delivery"
    },
    "…"
  ],
  "total": 2
}
```

## `GET /deliveries/counts`

```bash
curl "$API/deliveries/counts" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "in_progress": 301,
  "to_assign": 1,
  "delivered_today": 0,
  "failed": 805
}
```

`GET /deliveries?state=in_progress` liste les livraisons affectées ou en route, celles à risque puis les plus urgentes d'abord ; `state=delivered_today` celles livrées depuis le début du jour tunisien. `GET /orders?to_assign=true` donne les commandes confirmées sans livreur. `delay_alert` signale une alerte de retard ouverte ; il reste `false` pour un client ou un livreur.

`state=finished` liste les livraisons terminées (`delivered` ou `failed`), la plus récente d'abord : c'est l'historique d'un livreur, que `status=delivered` ou `status=failed` restreint à un type. Chaque livraison porte `finished_at` (fin d'une livraison terminée, `null` sinon ; un échec n'a pas de date propre, c'est celle de son expédition), `order_total` (total de la commande) et `payment_method` (méthode du dernier paiement de la commande : `card`, `cash_on_delivery`, `e_dinar` ou `bank_transfer`, `null` sans paiement). Un livreur ne voit que ses livraisons.

## `GET /deliveries/{id}`

```bash
curl "$API/deliveries/86704" \
  -H "Authorization: Bearer $CARRIER"
```

Réponse `200` :

```json
{
  "id": 86704,
  "order_id": 90698,
  "carrier_id": 4,
  "carrier_company": "Trabelsi Livraison",
  "carrier_phone": null,
  "status": "assigned",
  "shipped_at": null,
  "promised_at": "2026-12-02T12:00:00Z",
  "delivered_at": null,
  "finished_at": null,
  "distance_km": "18.5",
  "delay_reason": null,
  "client_rating": null,
  "delay_alert": false,
  "client_name": "Amira Ben Salah",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "amount_to_collect": "74.584",
  "order_total": "74.584",
  "payment_method": "cash_on_delivery"
}
```

## `PUT /deliveries/{id}/status`

Puis `delivered`, ou `failed` avec `delay_reason`.

```bash
curl -X PUT "$API/deliveries/86704/status" \
  -H "Authorization: Bearer $CARRIER" \
  -H 'Content-Type: application/json' \
  -d '{"status": "in_transit"}'
```

Réponse `200` :

```json
{
  "id": 86704,
  "order_id": 90698,
  "carrier_id": 4,
  "carrier_company": "Trabelsi Livraison",
  "carrier_phone": null,
  "status": "in_transit",
  "shipped_at": "2026-11-29T09:50:45.713959Z",
  "promised_at": "2026-12-02T12:00:00Z",
  "delivered_at": null,
  "finished_at": null,
  "distance_km": "18.5",
  "delay_reason": null,
  "client_rating": null,
  "delay_alert": false,
  "client_name": "Amira Ben Salah",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "amount_to_collect": "74.584",
  "order_total": "74.584",
  "payment_method": "cash_on_delivery"
}
```

## `PUT /deliveries/{id}/rating`

```bash
curl -X PUT "$API/deliveries/86704/rating" \
  -H "Authorization: Bearer $CLIENT" \
  -H 'Content-Type: application/json' \
  -d '{"rating": 5}'
```

Réponse `200` :

```json
{
  "id": 86704,
  "order_id": 90698,
  "carrier_id": 4,
  "carrier_company": "Trabelsi Livraison",
  "carrier_phone": null,
  "status": "delivered",
  "shipped_at": "2026-11-29T09:50:45.713959Z",
  "promised_at": "2026-12-02T12:00:00Z",
  "delivered_at": "2026-11-29T09:50:45.729938Z",
  "finished_at": "2026-11-29T09:50:45.729938Z",
  "distance_km": "18.5",
  "delay_reason": null,
  "client_rating": 5,
  "delay_alert": false,
  "client_name": "Amira Ben Salah",
  "governorate": "Tunis",
  "delivery_address": "12 rue de Carthage",
  "delivery_phone": "20123456",
  "amount_to_collect": "0",
  "order_total": "74.584",
  "payment_method": "cash_on_delivery"
}
```

## `PUT /products/{id}/review`

```bash
curl -X PUT "$API/products/756/review" \
  -H "Authorization: Bearer $CLIENT" \
  -H 'Content-Type: application/json' \
  -d '{"rating": 4}'
```

Réponse `200` :

```json
{
  "id": 21872,
  "product_id": 756,
  "author": "Amira",
  "rating": 4,
  "created_at": "2026-11-29T09:50:45.760821Z"
}
```

## `GET /products/{id}/reviews`

```bash
curl "$API/products/756/reviews"
```

Réponse `200` :

```json
{
  "average": 4.0,
  "total": 1,
  "distribution": [0, 0, 0, 1, 0],
  "own_rating": null,
  "items": [
    {
      "id": 21872,
      "product_id": 756,
      "author": "Amira",
      "rating": 4,
      "created_at": "2026-11-29T09:50:45.760821Z"
    }
  ]
}
```

`distribution` donne le nombre de notes de 1, 2, 3, 4 puis 5. Avec le jeton d'un client,
`own_rating` donne sa propre note.

## `DELETE /reviews/{id}`

```bash
curl -X DELETE "$API/reviews/21872" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse : `204`, sans contenu.
