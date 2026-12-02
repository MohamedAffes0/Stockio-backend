# Règles métier

[← README du backend](../README.md)

**Cycle d'une commande**

```mermaid
stateDiagram-v2
    [*] --> pending
    pending --> confirmed
    pending --> cancelled
    confirmed --> shipped
    confirmed --> cancelled
    shipped --> delivered
    shipped --> returned
    delivered --> returned
```

- La création se fait en **une seule transaction** : vérification du stock, prix, coupon, décrément du stock, paiement `pending`, panier vidé. Tout réussit ou rien.
- Le panier **ne réserve pas** le stock.
- **Prix** : meilleure promotion en cours sur chaque ligne, puis le coupon, puis les frais de livraison.
- **Coupons** : une seule utilisation par client. Une commande annulée rend le coupon.
- **Annulation** : possible avant l'expédition, le stock est rendu.
- **Livraison** : quand elle existe, c'est elle qui fait avancer la commande (`delivered` la marque payée, `failed` la retourne).
- **Stock** : `PUT /products/{id}` ne le modifie pas, pour ne pas écraser les commandes en cours.
- **Accès concurrents** : les lignes concernées sont verrouillées (`FOR UPDATE`). La commande est toujours verrouillée avant la livraison.
