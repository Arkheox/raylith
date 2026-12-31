# Consignes : mettre en ligne raylith.arkheox.com

De la part de TONY. Fichier provisoire : il sera supprimé quand le site répondra.

**Ce dépôt est public : n'écris ici aucun secret, jeton, adresse mail ni identifiant de compte.**

1. **Ne change pas le code.** Les pages de Raylith sont déjà dans le dépôt `arkheox-landing`, branche `main`. Ne touche ni au projet du site ELI-GIS, ni au site principal arkheox.com.

2. **Règle le projet Cloudflare Pages `raylith`**, relié à `arkheox-landing` :

   | Réglage | Valeur |
   |---|---|
   | Branche de production | `main` |
   | Commande de construction | `npm run build:raylith` |
   | Dossier de sortie | `dist-raylith` |
   | Dossier racine | vide (la racine du dépôt) |
   | Variable d'environnement | `NODE_VERSION` = `22` |
   | Mise en ligne automatique depuis `main` | activée |

3. **Lance une première mise en ligne**, attends la fin, puis vérifie que ces deux pages s'affichent :
   - https://raylith.arkheox.com : l'accueil, « The rock microscope, in your computer. »
   - https://raylith.arkheox.com/fr/docs : la documentation, avec `pip install raylith`

4. **Écris le résultat ci-dessous, sous « Réponse »** : ce qui marche, ce qui bloque, et le message d'erreur exact s'il y en a un, sans aucun secret. Puis fais un commit de ce seul fichier sur `dev`, avec `[skip ci]` dans son message, et pousse-le.

## Réponse


31 décembre 2026. **Le site est en ligne, rien ne bloque.**

- Projet Cloudflare Pages `raylith` réglé comme dans le tableau ci-dessus. Mise en ligne automatique depuis `main` : activée.
  Les autres branches ne sont pas mises en ligne, comme pour ELI-GIS.
- Première mise en ligne réussie : 15 pages construites, 148 fichiers envoyés.
- Domaine `raylith.arkheox.com` : actif, en HTTPS.
- https://raylith.arkheox.com : répond 200, avec « The rock microscope, in your computer. »
- https://raylith.arkheox.com/fr/docs : répond 200, avec `pip install raylith`.
- Ces deux pages ont été ouvertes dans un navigateur : aucun fichier manquant, aucune erreur. Les autres pages n'ont pas été vérifiées.
- Le code, le projet du site ELI-GIS et le site principal n'ont pas été touchés.
