# Requêtes de l'API

[← README du backend](../README.md)

Les corps sont en JSON. Les montants sont des **chaînes** (`"12.500"`), en TND avec 3 décimales. Les dates sont au format ISO 8601.

Les listes acceptent en général `limit` (20 par défaut, 100 au maximum) et `offset`, et répondent `{ "items": [...], "total": n }`.

## Exemples

Chaque route a un exemple `curl` et sa réponse :

| Fichier | Routes |
|---|---|
| [Comptes et authentification](api/comptes.md) | santé, connexion, utilisateurs, profils, livreurs |
| [Catalogue](api/catalogue.md) | catégories, produits, images, promotions |
| [Achat et livraison](api/achat-livraison.md) | panier, coupons, commandes, livraisons, avis |
| [Pilotage et ML](api/pilotage-ml.md) | statistiques, prévisions, alertes, ciblage, suggestions |

Les réponses viennent d'une exécution sur les données d'exemple : les identifiants et les valeurs seront différents chez vous. Les listes sont réduites à leur premier élément (`"…"`) et les jetons sont raccourcis.

Les commandes utilisent des variables à définir d'abord (le jeton est le `access_token` de `/auth/login`) :

```bash
API=http://127.0.0.1:3000
ADMIN=...      # jeton d'un admin
CLIENT=...     # jeton d'un client
CARRIER=...    # jeton d'un livreur
```

Avec le shell **fish** :

```fish
set API http://127.0.0.1:3000
set CLIENT (curl -s "$API/auth/login" -H 'Content-Type: application/json' \
  -d '{"email":"client@exemple.tn","password":"motdepasse123"}' | jq -r .access_token)
```

Le détail de chaque champ est dans Swagger UI (`--features openapi`).

## Routes

Accès : **P** public, **U** utilisateur connecté, **C** client, **L** livreur, **A** admin.

### Comptes

| Requête | Accès | Rôle |
|---|---|---|
| `GET /health` | P | serveur et base disponibles |
| `POST /auth/register`, `/auth/login`, `/auth/refresh` | P | inscription, connexion, renouvellement |
| `POST /auth/logout` · `GET /auth/me` | U | déconnexion, profil |
| `GET /users` (`role`, `q`, `limit`, `offset`) | A | liste avec détails livreurs ; `q` cherche dans le nom, l'e-mail et le téléphone |
| `GET /users/counts` | A | nombre d'utilisateurs par rôle |
| `POST /users` | A | création |
| `GET`, `PUT /users/{id}` · `PUT /users/{id}/password` | A ou soi-même | compte, mot de passe ; les réponses incluent `is_active` |
| `PUT /users/{id}/active` `{ active }` | A | activer ou désactiver (pas son propre compte) |
| `DELETE /users/{id}` | A | suppression (pas son propre compte) |
| `GET`, `PUT /clients/me` | C | profil client (facultatif) |
| `GET /carriers` | A | livreurs (`zone`, `vehicle_type`, `q`), avec leurs livraisons en cours |
| `GET /carriers/counts` | A | livreurs par véhicule |
| `GET`, `PUT /carriers/{id}` | A ou soi-même | fiche livreur |

### Catalogue

| Requête | Accès | Rôle |
|---|---|---|
| `GET /categories`, `/categories/{id}` | P | catégories (`name`, `icon` facultative) |
| `POST`, `PUT`, `DELETE /categories[/{id}]` | A | gestion ; `multipart` : `name` et fichier SVG `icon` |
| `GET /products` (`q`, `category_id`, `state`), `/products/{id}` | P | produits, avec la promotion en cours ; `state` : A |
| `GET /products/counts` | A | nombre de produits par état |
| `POST`, `PUT`, `DELETE /products[/{id}]` | A | gestion |
| `POST /products/{id}/stock` `{change}` | A | ajouter ou retirer du stock |
| `GET /products/{id}/images` | P | adresses des images |
| `POST /products/{id}/images` · `DELETE .../{file}` | A | ajout, suppression |
| `GET /promotions` (`state`, `product_id`), `/promotions/{id}` | P | promotions ; `state` (`running`/`scheduled`/`ended`) : A ; chaque promotion porte `product_sku`, `product_image` |
| `GET /promotions/counts` | A | nombre par état (`running`, `scheduled`, `ended`) |
| `POST`, `PUT`, `DELETE /promotions[/{id}]` | A | gestion |
| `GET /products/{id}/reviews` | P | notes, moyenne, répartition ; note du client connecté |
| `PUT /products/{id}/review` `{rating}` | C | noter un produit reçu |
| `DELETE /reviews/{id}` | auteur ou A | suppression |

### Achat et livraison

| Requête | Accès | Rôle |
|---|---|---|
| `GET /shipping` | P | frais de livraison et seuil de gratuité |
| `GET`, `DELETE /cart` | C | voir, vider le panier |
| `PUT`, `DELETE /cart/items/{product_id}` | C | fixer la quantité, retirer |
| `POST /orders` | C | commander le panier |
| `GET /orders`, `/orders/{id}` | C (les siennes), A | commandes (`status`, `to_assign`, `limit`, `offset`), avec le client, les remises et le paiement ; le détail ajoute les articles et la livraison |
| `GET /orders/counts` | A | nombre de commandes par statut |
| `POST /orders/{id}/cancel` | C, A | annuler |
| `PUT /orders/{id}/status` `{status}` | A | étape suivante |
| `GET /coupons` (`tab`, `client_id`), `/coupons/{id}` | C (utilisables), A | coupons ; `tab` (`running`/`general`/`personal`/`ended`) : A ; chaque coupon porte `state`, `client_name`, `times_used`, `last_used_at` |
| `GET /coupons/counts` | A | nombre par onglet (`running`, `general`, `personal`, `ended`, `personal_used`) |
| `POST`, `PUT`, `DELETE /coupons[/{id}]` | A | gestion |
| `GET /deliveries` (`status`, `state`, `order_id`), `/deliveries/{id}` | U (selon le rôle) | livraisons ; `state` : `in_progress`, `delivered_today`, `finished` (livrées ou échouées, historique) |
| `GET /deliveries/counts` | A | nombre par onglet, et commandes à affecter |
| `POST /deliveries` · `PUT /deliveries/{id}` | A | affecter, replanifier |
| `PUT /deliveries/{id}/status` | L, A | `in_transit`, `delivered`, `failed` |
| `PUT /deliveries/{id}/rating` `{rating}` | C | noter la livraison |

### Pilotage et ML

| Requête | Accès | Rôle |
|---|---|---|
| `GET /stats/overview`, `/stats/sales`, `/stats/top-products` | A | tableau de bord (`from`, `to`) |
| `GET /alerts` (`product_id`, …) · `PUT /alerts/{id}/resolve` | A | alertes |
| `POST /alerts/refresh` | A | recalculer les alertes de stock |
| `GET /forecasts`, `/products/{id}/forecast` | A | prévisions de demande |
| `POST /forecasts/refresh` · `GET /forecasts/status` | A | relancer, suivre le calcul |
| `GET /coupons/candidates` | A | clients à cibler |
| `POST /coupons/campaigns` | A | un coupon personnel par client choisi |
| `GET /recommendations` | P | suggestions (personnalisées si client) |
| `GET /cart/recommendations` | C | suggestions liées au panier |

## Codes de réponse

| Code | Signification |
|---|---|
| `200`, `201`, `202`, `204` | réussite, création, tâche lancée, sans contenu |
| `401` / `403` | jeton absent ou invalide / rôle non autorisé |
| `404` | ressource introuvable |
| `409` | conflit avec l'état actuel (stock, statut, doublon, élément utilisé) |
| `413` / `422` | fichier trop gros / donnée invalide |
| `429` | trop d'essais de connexion |
| `500` / `503` | erreur interne (détail dans les journaux) / service indisponible |

Les erreurs sont renvoyées avec le code HTTP, sans message détaillé de l'application.
