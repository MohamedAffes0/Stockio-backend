# Tests

[← README du backend](../README.md)

Depuis `backend/` :

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                                     # sans base de données
TEST_DATABASE_URL=postgresql://utilisateur:mot_de_passe@localhost:5432/postgres \
  cargo test --features db-tests               # routes, avec PostgreSQL
```

Chaque test de route crée sa propre base puis la supprime (le rôle PostgreSQL doit avoir `CREATEDB`). La CI GitHub exécute ces contrôles à chaque push.

Avec le shell **fish**, préfixez la commande par `env TEST_DATABASE_URL=...`.
