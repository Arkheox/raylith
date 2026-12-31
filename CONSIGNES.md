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

