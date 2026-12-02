# Authentification

[← README du backend](../README.md)

Trois rôles : **admin**, **client**, **carrier** (livreur).

```mermaid
sequenceDiagram
    participant C as Client
    participant A as API
    C->>A: POST /auth/login (email, mot de passe)
    A-->>C: access_token + refresh_token
    C->>A: requête avec "Authorization: Bearer <access_token>"
    A-->>C: réponse
    C->>A: POST /auth/refresh (refresh_token)
    A-->>C: nouvel access_token
```

- **Mots de passe** : Argon2id, 8 caractères minimum. Les comptes des données d'exemple ont un hash factice et ne peuvent pas se connecter.
- **Jetons** : JWT signés HS256, contenant l'identifiant, le rôle et l'expiration.
- **Inscription** : `/auth/register` ne crée que des clients. Les admins et les livreurs sont créés par un admin (`POST /users`).
- **Anti force brute** : 5 essais par e-mail en 15 minutes, puis `429` avec l'en-tête `Retry-After`. Compteur en mémoire.
- **Routes publiques enrichies** : sur le catalogue, un admin connecté voit aussi les champs de gestion. Un jeton invalide donne `401`.

**Limites à connaître** : les jetons ne sont pas stockés côté serveur. La déconnexion consiste à les effacer côté client, et un changement de mot de passe ne les invalide pas. Un jeton d'accès garde son rôle jusqu'à son expiration.

Protéger une route dans le code :

```rust
pub async fn handler(user: AuthenticatedUser) -> Result<StatusCode, StatusCode> {
    user.require(Role::Admin)?;   // 403 sinon ; 401 sans jeton valide
    // ...
}
```
