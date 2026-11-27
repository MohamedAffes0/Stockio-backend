# Service ML

[← README du backend](../README.md)

| Situation | Comportement |
|---|---|
| Suggestions | délai de 3 s ; en cas d'échec, `mode: "unavailable"` et liste vide |
| Tâches lancées par l'admin | `202` ; `409` si une tâche tourne, `503` si le service échoue |
| Risque de retard | calculé en arrière-plan au départ de la livraison ; un échec ne bloque pas le livreur |

Après une suggestion, les produits sont relus en base : seuls les produits actifs et en stock sont renvoyés.
