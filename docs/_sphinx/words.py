"""The words around the pages, in each language. A page never mixes two languages."""
WORDS = {
    "en": {
        "home": "/", "site": "Back to the site", "search": "Search the documentation", "none": "Nothing found", "theme": "Light or dark",
        "menu": "Menu", "rest": "The full guide and the code are on GitHub:", "guide": "read the guide", "toc": "On this page",
        "see": "See also", "skip": "Skip to content", "copy": "Copy", "copied": "Copied", "other": "Français",
        "made": "Written for Raylith {version}. Every example on this page was run, and its images were computed by Raylith.",
        "type": "Type", "unit": "Unit", "default": "Default", "allowed": "Accepted values", "required": "Required", "yes": "yes", "no": "no",
        "where": "Where to write it", "studio": "In the studio", "says": "What Raylith answers", "prints": "What it prints",
        "writes": "What it writes",
        "ppl": "plain light", "xpl": "crossed polars", "rl": "reflected light", "field": "field of", "in": "In", "whole": "The whole rock",
        "key": "Key", "option": "Option", "what": "What it does", "signature": "Signature", "named": "by name only", "needed": "required", "colon": ":",
        "class": "Classes", "function": "Functions", "module": "Modules",
        "limits": {
            r"between (\S+) and ([\d.]+)": r"from \1 to \2", r"more than 0": "any number above 0", r"(\S+) or more": r"\1 or more", r"true or false": "`true` or `false`",
            r"unknown mineral": "a name of `raylith list minerals`", r"a known name or Rock": "a name of `raylith list rocks`, or a rock written in place",
            r"list of 3 values$|list of 3 values[^o]*$": "a list of 3 numbers", r"must be a list$|must be a list, got.*$": "a list", r"^$": "any number",
        },
        "types": {"number": "number", "integer": "whole number", "string": "text", "boolean": "yes or no", "array": "list", "object": "group of keys"},
    },
    "fr": {
        "home": "/fr", "site": "Retour au site", "search": "Chercher dans la documentation", "none": "Rien trouvé", "theme": "Clair ou sombre",
        "menu": "Menu", "rest": "Le guide complet (en anglais) et le code sont sur GitHub :", "guide": "lire le guide", "toc": "Sur cette page",
        "see": "Voir aussi", "skip": "Aller au contenu", "copy": "Copier", "copied": "Copié", "other": "English",
        "made": "Écrit pour Raylith {version}. Chaque exemple de cette page a été exécuté, et ses images sont calculées par Raylith.",
        "type": "Type", "unit": "Unité", "default": "Valeur par défaut", "allowed": "Valeurs admises", "required": "Obligatoire", "yes": "oui", "no": "non",
        "where": "Où l’écrire", "studio": "Dans le studio", "says": "Ce que répond Raylith", "prints": "Ce qui s’affiche",
        "writes": "Ce qui est écrit",
        "ppl": "lumière naturelle", "xpl": "lumière polarisée", "rl": "lumière réfléchie", "field": "champ de", "in": "Dans", "whole": "La roche entière",
        "key": "Clé", "option": "Option", "what": "Ce qu’il fait", "signature": "Signature", "named": "par son nom seulement", "needed": "obligatoire", "colon": " :",
        "class": "Classes", "function": "Fonctions", "module": "Modules",
        "limits": {
            r"between (\S+) and ([\d.]+)": r"de \1 à \2", r"more than 0": "tout nombre supérieur à 0", r"(\S+) or more": r"\1 ou plus", r"true or false": "`true` ou `false`",
            r"unknown mineral": "un nom de `raylith list minerals`", r"a known name or Rock": "un nom de `raylith list rocks`, ou une roche écrite sur place",
            r"list of 3 values$|list of 3 values[^o]*$": "une liste de 3 nombres", r"must be a list$|must be a list, got.*$": "une liste", r"^$": "tout nombre",
        },
        "types": {"number": "nombre", "integer": "nombre entier", "string": "texte", "boolean": "oui ou non", "array": "liste", "object": "groupe de clés"},
    },
}
