# Comptes et authentification

[← Liste des routes](../api.md)

## `GET /health`

```bash
curl "$API/health"
```

Réponse : `200`, sans contenu.

## `POST /auth/register`

```bash
curl -X POST "$API/auth/register" \
  -H 'Content-Type: application/json' \
  -d '{
  "email": "nouveau@exemple.tn",
  "password": "motdepasse123",
  "full_name": "Sami Gharbi",
  "phone": "20123456"
}'
```

Réponse `201` :

```json
{
  "access_token": "eyJ0eXAiOiJKV1QiLCJh…",
  "refresh_token": "eyJ0eXAiOiJKV1QiLCJh…"
}
```

## `POST /auth/login`

```bash
curl -X POST "$API/auth/login" \
  -H 'Content-Type: application/json' \
  -d '{"email": "client@exemple.tn", "password": "motdepasse123"}'
```

Réponse `200` :

```json
{
  "access_token": "eyJ0eXAiOiJKV1QiLCJh…",
  "refresh_token": "eyJ0eXAiOiJKV1QiLCJh…"
}
```

## `POST /auth/refresh`

Renvoie un nouveau jeton d'accès.

```bash
curl -X POST "$API/auth/refresh" \
  -H 'Content-Type: application/json' \
  -d '{
  "refresh_token": "<refresh_token>"
}'
```

Réponse `200` :

```json
{
  "access_token": "eyJ0eXAiOiJKV1QiLCJh…",
  "refresh_token": "eyJ0eXAiOiJKV1QiLCJh…"
}
```

## `POST /auth/logout`

```bash
curl -X POST "$API/auth/logout" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse : `204`, sans contenu.

## `GET /auth/me`

```bash
curl "$API/auth/me" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse `200` :

```json
{
  "id": 783,
  "email": "client@exemple.tn",
  "full_name": "Amira Ben Salah",
  "phone": null,
  "role": "client"
}
```

## `GET /users`

Filtres facultatifs : `role` (`client`, `carrier`, `admin`) et `q` (partie du nom, de l'e-mail ou du téléphone, sans tenir compte de la casse). Chaque item inclut les détails du livreur (`company_name`, `vehicle_type`, `zone`) quand le rôle est `carrier` ; ces champs sont `null` pour les autres rôles.

```bash
curl "$API/users?role=client&limit=1" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "items": [
    {
      "id": 44,
      "email": "fares.haddad.44@stockio.test",
      "full_name": "Fares Haddad",
      "phone": null,
      "role": "client",
      "is_active": true,
      "company_name": null,
      "vehicle_type": null,
      "zone": null
    }
  ],
  "total": 8001
}
```

Exemple avec un livreur :

```bash
curl "$API/users?role=carrier&limit=1" \
  -H "Authorization: Bearer $ADMIN"
```

```json
{
  "items": [
    {
      "id": 4,
      "email": "livreur@exemple.tn",
      "full_name": "Karim Trabelsi",
      "phone": null,
      "role": "carrier",
      "is_active": true,
      "company_name": "Rapido 1",
      "vehicle_type": "moto",
      "zone": "Béja"
    }
  ],
  "total": 40
}
```

## `GET /users/counts`

Nombre d'utilisateurs par rôle (global, sans filtre de recherche). Utilisé pour les onglets de la liste admin.

```bash
curl "$API/users/counts" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{ "all": 8043, "clients": 8000, "carriers": 40, "admins": 3 }
```

## `POST /users`

```bash
curl -X POST "$API/users" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "email": "livreur2@exemple.tn",
  "password": "motdepasse123",
  "role": "carrier",
  "full_name": "Nizar Jlassi",
  "phone": "98765432",
  "carrier": {
    "company_name": "Rapide Express",
    "vehicle_type": "camionnette",
    "zone": "Sousse"
  }
}'
```

Réponse `201` :

```json
{
  "id": 8046,
  "email": "livreur2@exemple.tn",
  "full_name": "Nizar Jlassi",
  "phone": "98765432",
  "role": "carrier",
  "is_active": true
}
```

## `GET /users/{id}`

```bash
curl "$API/users/8046" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{
  "id": 8046,
  "email": "livreur2@exemple.tn",
  "full_name": "Nizar Jlassi",
  "phone": "98765432",
  "role": "carrier",
  "is_active": true
}
```

## `PUT /users/{id}`

```bash
curl -X PUT "$API/users/8046" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{
  "email": "livreur2@exemple.tn",
  "full_name": "Nizar Jlassi",
  "phone": "98000111"
}'
```

Réponse `200` :

```json
{
  "id": 8046,
  "email": "livreur2@exemple.tn",
  "full_name": "Nizar Jlassi",
  "phone": "98000111",
  "role": "carrier",
  "is_active": true
}
```

## `PUT /users/{id}/active`

Active ou désactive un compte (admin, pas son propre compte). Un compte désactivé ne peut plus se connecter.

```bash
curl -X PUT "$API/users/8046/active" \
  -H "Authorization: Bearer $ADMIN" \
  -H 'Content-Type: application/json' \
  -d '{ "active": false }'
```

Réponse : `204`, sans contenu.

## `PUT /users/{id}/password`

```bash
curl -X PUT "$API/users/783/password" \
  -H "Authorization: Bearer $CLIENT" \
  -H 'Content-Type: application/json' \
  -d '{
  "current_password": "motdepasse123",
  "new_password": "nouveau-mdp-123"
}'
```

Réponse : `204`, sans contenu.

## `DELETE /users/{id}`

```bash
curl -X DELETE "$API/users/8046" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse : `204`, sans contenu.

## `PUT /clients/me`

```bash
curl -X PUT "$API/clients/me" \
  -H "Authorization: Bearer $CLIENT" \
  -H 'Content-Type: application/json' \
  -d '{
  "birth_date": "1998-04-12",
  "sex": "F",
  "governorate": "Tunis",
  "city": "La Marsa",
  "occupation": "employe",
  "education_level": "licence",
  "marital_status": "celibataire",
  "household_size": 3,
  "income_bracket": "moyen",
  "consent_profiling": true,
  "interests": [
    1,
    2
  ]
}'
```

Réponse `200` :

```json
{
  "birth_date": "1998-04-12",
  "sex": "F",
  "governorate": "Tunis",
  "city": "La Marsa",
  "occupation": "employe",
  "education_level": "licence",
  "marital_status": "celibataire",
  "household_size": 3,
  "income_bracket": "moyen",
  "consent_profiling": true,
  "interests": [
    1,
    2
  ]
}
```

## `GET /clients/me`

```bash
curl "$API/clients/me" \
  -H "Authorization: Bearer $CLIENT"
```

Réponse `200` :

```json
{
  "birth_date": "1998-04-12",
  "sex": "F",
  "governorate": "Tunis",
  "city": "La Marsa",
  "occupation": "employe",
  "education_level": "licence",
  "marital_status": "celibataire",
  "household_size": 3,
  "income_bracket": "moyen",
  "consent_profiling": true,
  "interests": [
    1,
    2
  ]
}
```

## `GET /carriers`

Filtres facultatifs : `zone` (gouvernorat exact), `vehicle_type` (`moto`, `voiture`, `camionnette`, `camion`) et `q` (partie du nom, de la société ou de la zone, sans tenir compte de la casse).

```bash
curl "$API/carriers?vehicle_type=moto&q=rapido" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
[
  {
    "user_id": 4,
    "full_name": "Karim Trabelsi",
    "email": "livreur@exemple.tn",
    "phone": null,
    "company_name": "Rapido 1",
    "vehicle_type": "moto",
    "zone": "Béja",
    "deliveries_in_progress": 4
  },
  "…"
]
```

## `GET /carriers/counts`

Nombre de livreurs par véhicule, pour les onglets de la liste (admin).

```bash
curl "$API/carriers/counts" \
  -H "Authorization: Bearer $ADMIN"
```

Réponse `200` :

```json
{ "all": 40, "moto": 14, "voiture": 26, "camionnette": 0, "camion": 0 }
```

## `GET /carriers/{id}`

```bash
curl "$API/carriers/4" \
  -H "Authorization: Bearer $CARRIER"
```

Réponse `200` :

```json
{
  "user_id": 4,
  "full_name": "Karim Trabelsi",
  "email": "livreur@exemple.tn",
  "phone": null,
  "company_name": "Rapido 1",
  "vehicle_type": "moto",
  "zone": "Béja",
  "deliveries_in_progress": 4
}
```

## `PUT /carriers/{id}`

```bash
curl -X PUT "$API/carriers/4" \
  -H "Authorization: Bearer $CARRIER" \
  -H 'Content-Type: application/json' \
  -d '{
  "company_name": "Trabelsi Livraison",
  "vehicle_type": "camionnette",
  "zone": "Tunis"
}'
```

Réponse `200` :

```json
{
  "user_id": 4,
  "full_name": "Karim Trabelsi",
  "email": "livreur@exemple.tn",
  "phone": null,
  "company_name": "Trabelsi Livraison",
  "vehicle_type": "camionnette",
  "zone": "Tunis",
  "deliveries_in_progress": 4
}
```
