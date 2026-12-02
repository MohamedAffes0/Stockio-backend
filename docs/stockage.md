# Stockage des images

[← README du backend](../README.md)

Les images sont des fichiers sur disque (`UPLOAD_DIR`), la base ne garde que leurs adresses (`/uploads/products/<uuid>.webp`).

```mermaid
flowchart LR
    U[Envoi multipart<br/>champ images] --> V[Contrôle<br/>nombre et taille]
    V --> C[Compression<br/>en parallèle]
    C --> E[Écriture<br/>en parallèle]
    E --> B[(Adresses<br/>en base)]
```

**Limites** : 10 images par produit, 5 Mo par fichier, sources de 8000 px au maximum. Formats acceptés : JPEG, PNG, WebP et GIF (première image), reconnus d'après le contenu et non le nom.

**Compression**

1. L'orientation de la photo (EXIF) est appliquée, puis les métadonnées sont abandonnées.
2. L'image est réduite à 1920 px au maximum, proportions conservées.
3. Elle est réencodée en **WebP avec perte**, la transparence étant conservée. La qualité dépend de la taille :

| Pixels (après réduction) | Qualité |
|---|---|
| jusqu'à 640×480 | 90 |
| jusqu'à 1280×720 | 55 |
| jusqu'à 1920×1080 | 25 |
| au-delà | 10 |

**Multithreading**

- Chaque compression s'exécute sur le pool de threads bloquants (`spawn_blocking`).
- Un **sémaphore** limite à **une compression par cœur**, toutes requêtes confondues, car une image décodée occupe beaucoup de mémoire.
- L'**ordre d'envoi est conservé** : la première image reste l'image principale.
- Les écritures sur disque sont lancées ensemble (`join_all`).

**Cohérence entre disque et base**

- Une seule image illisible rejette tout le lot (`422`).
- Si l'écriture ou l'enregistrement échoue, les fichiers déjà écrits sont supprimés.
- À la suppression, la base est mise à jour **avant** le fichier : une annulation ne perd jamais d'image.

**Visibilité** : les fichiers sous `/uploads` sont publics. La liste des images d'un produit inactif est cachée, mais une adresse déjà connue reste accessible.

## Icônes des catégories

Un admin envoie un fichier SVG avec la catégorie (`/uploads/categories/<uuid>.svg`), 64 Ko au plus. Il est gardé tel quel, sans compression. Remplacer l'icône ou supprimer la catégorie efface l'ancien fichier.

**Sécurité** : un SVG peut contenir du script. Un fichier avec une balise `<script` est refusé, mais ce contrôle n'est pas un nettoyage : la protection vient des en-têtes de `/uploads` (`Content-Security-Policy` avec `sandbox`, `nosniff`), qui empêchent tout script d'un fichier ouvert directement. Le frontend doit afficher une icône avec `<img>`, jamais insérer son contenu dans la page.
