# Registre des minéraux : ce qui est vérifié, ce qui ne l'est pas

Ce fichier garde chaque constat sur l'exactitude des minéraux de Raylith, pour ne jamais repartir de zéro. Commencé le 30 décembre 2026.

## Comment reprendre le travail

1. Lire ce fichier en entier, surtout « Ordre des corrections » et « Pistes sans résultat ».
2. Refaire la planche : `python scripts/mineral_plate.py sortie.jpg andalusite sillimanite` (sans nom de minéral : tous, environ une minute et demie). Même échelle, même
   lampe, même épaisseur (30 µm) pour tous. À gauche le cristal est couché, à droite il est vu de bout.
3. Corriger **un seul minéral à la fois** dans `catalog/mineral_catalog.yml` (ou dans le moteur), avec un test par valeur, une image avant et après, puis
   `scripts/check.sh` avant d'envoyer. Écrire ici la correction et son commit, et envoyer tout de suite.
4. Vérifier que les roches de la galerie restent bonnes : `rocks/`, `python/raylith/studio/rocks/`, `examples/twenty_rocks/`.

**Prochain à traiter :** les veines d'albite (perthite) de l'orthose et du microcline, trop fines et trop droites, puis les roches vues face à une seule lame. Les treize roches qui restaient à comparer l'ont été le 1er janvier 2027.

Règles : on regarde les photos des autres pour comparer, on note ce qu'on fait, on garde seulement des liens. Aucune image d'autrui n'est
copiée ni embarquée. Les photos déjà présentes dans `references/` et `docs/images/compare/` sont sous licence CC BY 4.0, avec leurs auteurs : elles restent.
Aucune clé du YAML ne change de nom.

## Les trois états

- **Validé** : la valeur de Raylith a été contrôlée à une source ouverte ce jour-là, avec son lien.
- **À l'œil** : l'image a été comparée à de vraies lames, sans mesure.
- **Pas vérifié** : personne n'a encore contrôlé.

Un verdict « juste » veut dire : aucun écart trouvé avec les sources ouvertes. Aucun pétrographe n'a encore relu.

## Verdicts

| Minéral | Nom français | Verdict | En un mot |
|---|---|---|---|
| `quartz` | quartz | juste | golfes de corrosion pour les laves : clé `gulfs` |
| `plagioclase` | plagioclase | juste | orientation optique mesurée depuis le 31 décembre |
| `orthoclase` | orthose | juste | nuages d'altération refaits, jugés à l'œil |
| `microcline` | microcline | juste | quadrillage refait, jugé à l'œil |
| `muscovite` | muscovite | juste | |
| `biotite` | biotite | juste | |
| `chlorite` | chlorite | juste | |
| `penninite` | pennine | juste | bleue, négative ; biréfringence jamais mesurée, réglée |
| `olivine` | olivine | juste | |
| `orthopyroxene` | orthopyroxène | juste |  |
| `augite` | augite | juste |  |
| `hornblende` | hornblende | juste | |
| `epidote` | épidote | juste | couleur par taches, jugée à l'œil |
| `garnet` | grenat | juste | inclusions : clé `inclusions` |
| `staurolite` | staurotide | juste | criblée de quartz avec la clé `inclusions` |
| `kyanite` | disthène | juste | |
| `sillimanite` | sillimanite | juste | |
| `andalusite` | andalousite | juste | |
| `tourmaline` | tourmaline | juste | bandes de couleur jugées à l'œil |
| `zircon` | zircon | juste | |
| `apatite` | apatite | juste | |
| `calcite` | calcite | juste |  |
| `lizardite` | lizardite | juste | |
| `antigorite` | antigorite | juste | |
| `iddingsite` | iddingsite | juste | ce n'est pas un minéral ; biréfringence estimée |
| `sphalerite` | blende | juste | teinte jugée à l'œil, elle change avec le fer |

En lumière réfléchie (31 décembre 2026) :

| Minéral | Nom français | Verdict | En un mot |
|---|---|---|---|
| `pyrite` | pyrite | juste | cube, refait |
| `chalcopyrite` | chalcopyrite | juste | sans ses macles fines |
| `bornite` | bornite | juste | teinte de la cassure fraîche ; la patine violette n'est pas faite |
| `galena` | galène | juste | cube et triangles d'arrachement, refaits |
| `tennantite` | tennantite | juste | tétraèdre, refait |
| `magnetite` | magnétite | juste | |
| `ilmenite` | ilménite | juste | |
| `sphalerite` | blende | juste | reflets internes jugés à l'œil |

Absents du catalogue, à décider plus tard : titanite, sanidine, cordiérite, glaucophane, actinote, clinozoïsite, dolomite, argiles, néphéline, leucite.

## Ordre des corrections

D'abord ce qui est faux et courant dans les roches, ensuite ce qui se voit.

Faits le 30 décembre 2026 : `chlorite`, `penninite`, `lizardite`, `iddingsite`, `epidote`, `andalusite`, `sillimanite`, `kyanite` (commit 9453bed), puis la boue de
`calcite` et les formes de `quartz` et de `calcite` (commit 2b833b7). Tests : `tests/test_minerals.py`. Le 31 décembre 2026 : les trois feldspaths, puis les dix autres minéraux transparents. Reste, dans l'ordre :

1. Fait le 1er janvier 2027 : les roches pas encore comparées à de vraies lames.
2. Fait le 1er janvier 2027 : inclusions de `staurolite` et `garnet`.
3. `hornblende` : macle {100}.
4. Fossiles du calcaire : trop simples (voir « Roches face à de vraies lames »).

## Combien de vraies lames par minéral

TONY demande plusieurs originaux par minéral, trois au moins, en lumière naturelle et entre polariseurs croisés (1er janvier 2027).

Compte au 2 janvier 2027, une lame par roche différente, jamais deux photos de la même :

- **Trois ou plus :** quartz (9), calcite (10), épidote (10), biotite (6), grenat (11), plagioclase (10), hornblende (5), chlorite (4), apatite (5), augite, tourmaline (6 chacun), orthose, staurotide, disthène, sillimanite, andalousite, muscovite (5 chacun), olivine, orthopyroxène (4 chacun), microcline, serpentines, iddingsite (3 chacun).
- **Moins de trois :** zircon (1), penninite (1), blende (1 en lumière transmise, 2 en lumière réfléchie), minerais opaques en lumière transmise (1 ; un minéral noir n'y montre que sa forme).
- **Comment faire vite :** la page d'une lame du Virtual Microscope donne son adresse `html5Assets` ; l'ouvrir, attendre, double-cliquer pour grossir, puis cocher XPL. Lames déjà repérées : [andalousite, Clooney](https://www.virtualmicroscope.org/content/m20-andalusite-hornfels-clooney-donegal), [cornéenne à andalousite](https://www.virtualmicroscope.org/content/andalusite-cordierite-hornfels), [granite à microcline S339 16](https://www.virtualmicroscope.org/content/s339-16-granite), et le [manuel des minéraux](https://www.virtualmicroscope.org/teaching-resources/manual-of-minerals/minerals) qui donne une lame pour presque chaque minéral.

## Atlas et catalogues regardés

TONY demande que l'aspect vienne des catalogues, pas de deux ou trois images (2 janvier 2027). Ce qui a été **vu**, photos ouvertes et regardées :

| Atlas | Minéraux regardés | Verdict |
|---|---|---|
| [Union College, K. Hollocher](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) | biotite, hornblende, chlorites, microcline, serpentine, épidote, zircon, apatite, opaques | couleurs de biotite, hornblende, chlorites, penninite et serpentine à reprendre ; le reste conforme |
| [A. Strekeisen](<https://www.alexstrekeisen.it/english/meta/calcite.php>) | calcite (30 photos) | la nôtre était devenue trop terne : reprise |
| [MINTS, Le Cap](https://mints.uwc.ac.za/mints/) | [calcite](https://mints.uwc.ac.za/mints/serieslist.php?id=1473600915), [quartz](https://mints.uwc.ac.za/mints/serieslist.php?id=1475482917), [apatite](https://mints.uwc.ac.za/mints/serieslist.php?id=1471458708), [épidote](https://mints.uwc.ac.za/mints/serieslist.php?id=1527714607) | quartz, apatite et épidote conformes ; calcite et nummulites reprises |
| [Virtual Microscope](https://virtualmicroscope.org/collections) | presque tous, lame par lame | voir chaque minéral |
| [IODP, expédition 330](https://publications.iodp.org/proceedings/330/104/104_f21.htm) | iddingsite | plus rouge que la nôtre : reprise |

**Pas vus, à ne pas citer comme vérifiés :** l'[atlas d'Oxford](https://users.earth.ox.ac.uk/~oesis/atlas/metmins) (seule la liste écrite a été lue, les photos n'ont pas chargé) ; l'atlas des carbonates de Manchester (page en panne) ; les photos du Smith College (site fermé par un contrôle ce jour-là ; ses fiches de valeurs avaient été lues le 30 décembre) ; l'atlas de Cambridge (livre payant). MINTS n'a pas de photos pour la biotite, la hornblende, la chlorite, la serpentine et la blende.

**Les onze autres, passés le 2 janvier 2027 au soir** dans deux atlas, [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) ([minéraux métamorphiques](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/metamorphic-minerals-in-thin-section/>)) et [A. Strekeisen](https://www.alexstrekeisen.it/english/meta/index.php) : environ quarante photos. Repris : grenat, augite, disthène, sillimanite, staurotide, tourmaline, muscovite. Justes, rien changé : plagioclase, olivine, orthopyroxène, andalousite, orthose (sauf ses veines d'albite). Leçon : le Virtual Microscope montre la lame de loin ; de près, les cassures et les clivages sont bien plus forts que nous ne les dessinions.

## Vraies lames de PetroNet (RAMS)

TONY propose les lames dont son IA se sert (2 janvier 2027) : [RAMS](https://zenodo.org/records/21704195), CC BY 4.0, 97 lames, huit minéraux tracés au contour (olivine, pyroxène, plagioclase, feldspath alcalin, quartz, biotite, muscovite, hornblende). C'est la meilleure source possible pour **mesurer** au lieu de juger à l'œil.

- **Mesuré le 2 janvier 2027 par la session PetroNet** (les chiffres viennent d'elle, cette session n'a pas lu les masques) : 80 lames d'entraînement contre 17 lames Raylith du commit 3c90a33. Lumière transmise, rapportée au quartz de la même lame, sinon au feldspath ; « sombre » : part des points sous la moitié de la clarté du cristal.

  | Minéral | Vraies lames (rouge / vert / bleu) | Raylith 3c90a33 | Sombre, vrai | Sombre, Raylith |
  |---|---|---|---|---|
  | Pyroxène | 0,36 / 0,39 / 0,39 (vert de 0,21 à 0,59 pour 80 % des lames) | 0,65 / 0,66 / 0,63 | 40 % | 17 % |
  | Hornblende | 0,24 | 0,24 | 30 % | 1 % |
  | Biotite | 0,28 / 0,19 / 0,09 (vert de 0,03 à 0,50) | 0,16 / 0,06 / 0,02 | 18 % | 1 % |
  | Olivine | bonne | bonne | 32 % | 16 % (4 lames) |
  | Feldspaths | | | 7 à 9 % | 0 à 1 % |
  | Muscovite | 0,91 | 1,00 | 3 % | 1 % |
  | Quartz | bon | bon | | |

  **Limites :** l'appareil photo de RAMS est très contrasté, ce qui grossit les parts sombres ; l'échelle est inconnue. C'est une direction, pas une cible.
- **Corrigé d'après ces mesures et les atlas (2 janvier 2027, soir).** Rien dans le moteur : seulement des valeurs du catalogue, que `minerals` remplace dans une recette. L'absorption suit l'orientation et l'épaisseur (loi de Beer-Lambert), vérifié à 15, 30 et 60 µm.
  - Biotite : moins sombre, moins orange, 0,31 / 0,19 / 0,08 dans le micaschiste ; quelques clivages ouverts ; extinction plus tachetée. **Pas de contradiction avec Granite-1 :** la recette `granite` avait déjà sa biotite claire, c'est celle du catalogue, dans les autres roches, qui était trop sombre.
  - Hornblende : couleur gardée ; clivages noirs et nets, quelques-uns ouverts.
  - Augite : un peu plus sombre, quelques clivages ouverts ; variété `brown` plus sombre. **Écart gardé :** l'atlas (gabbro I13) donne 0,79, RAMS 0,39. La teinte ordinaire reste près de l'atlas, `phases.color` et les recettes vont vers le sombre.
  - Orthopyroxène, olivine : cassures un peu plus ouvertes. Feldspaths : un peu plus de poussière dans la diorite et le gneiss.
  - Muscovite, quartz : rien changé.
- **Ce qui a pu être mesuré**, sur la seule photo de granite déjà dans `references/` (Granite-1, lame d'entraînement) : 15 plages de biotite, sans masque, triées par leur couleur. Lumière transmise, rapportée au quartz voisin (rouge, vert, bleu), la vraie puis la nôtre : sombre 0,25 / 0,19 / 0,13 et 0,26 / 0,16 / 0,09 ; moyenne 0,45 / 0,36 / 0,27 et 0,47 / 0,37 / 0,29 ; claire 0,60 / 0,50 / 0,40 et 0,60 / 0,51 / 0,41. La teinte brune du catalogue est juste ; la plus sombre est un peu trop orange.
- **Muscovite-Schist-2** (lame d'entraînement) : entre polariseurs croisés, les vraies muscovites sont jaunes, vertes et orange, les nôtres roses et bleues. Même minéral, autre épaisseur de lame, sans doute plus mince que 30 µm. Le journal de PetroNet le dit aussi : d'une lame de RAMS à l'autre, les couleurs changent comme si l'épaisseur ou la balance des blancs changeait beaucoup. Pour entraîner une IA, il faut donc **faire varier l'épaisseur et la lampe**, pas une valeur unique.
- **Lames réservées à l'examen de l'IA : ne jamais régler Raylith dessus.** Essai : Amphibolite-Schist-3, Charnockite-2, Dunite-3, Greisen-1, Pegmatite-3, Pyroxene-Monzonite-Porphyry-3, Spessartite-1, Syenite-3. Validation : Dacite-3, Granodiorite-1, Limburgite-1 et 3, Olivine-Dolerite-1 et 3, Quartz-Diorite-1 et 3, Tholeiitic-Basalt-2.
- **Problème trouvé.** Trois recettes de `rocks/` ont été réglées, bien avant ce jour, sur des lames de cette liste : `charnockite` (Charnockite-2), `dunite` (Dunite-3, regardée encore le 2 janvier pour ses fissures) et `tholeiitic_basalt` (Tholeiitic-Basalt-2). Si l'IA apprend avec ces trois roches de Raylith, son résultat sur ces trois lames sera trop flatteur. Ne pas mettre ces recettes dans l'entraînement, ou retirer ces trois lames de l'examen.
- **Règle de mesure :** lames d'entraînement seulement, étiquettes corrigées par `data/rams_fix/rams_label_fix.json` de PetroNet, couleur de chaque grain rapportée au quartz ou au verre de la même lame.

## Ce qui est calculé, ce qui est réglé à l'œil

Règle de TONY (2 janvier 2027) : l'image sort des calculs, à partir des valeurs de la recette ; rien n'est codé pour ressembler à une photo. Revue des changements depuis la 0.0.1 : aucune valeur propre à une roche ou à une photo dans le moteur ; tout ce qui suit se règle par la recette (`minerals`, `settings`, `phases`).

- **Calculé :** biréfringence, teintes entre polariseurs, extinction, angle des clivages et des macles, absorption selon l'orientation et l'épaisseur, adoucissement des couleurs par le cône de lumière (`light.cone`).
- **Valeur du catalogue posée à l'œil, d'après les lames citées :** les trois teintes d'absorption de chaque minéral et de ses variétés (`thin_section_color`, marquées `quality: estimate`) ; l'écart, la netteté et l'ouverture des clivages (`spacing_um`, `quality`, `width_um`) ; le nombre et l'ouverture des cassures ; les taches d'extinction des micas (`mottling_deg`).
- **Réglage de dessin, sans mesure derrière :** coins arrachés du polissage (`plucked_*`), bord des feuillets de mica (`wedge_blunt`), part des calcites maclées (`strain_chance`, `strain_second`), forme et répartition des inclusions, longueur inégale traversée dans une pâte fine (`aggregate.uneven`).
- **Pour passer de l'œil au calcul :** mesurer les spectres d'absorption (le catalogue le note `todo: spectral_absorption`) et la largeur réelle des clivages sur des lames à échelle connue.

## Constats, minéral par minéral

Date de tous les constats, sauf mention : 30 décembre 2026. « Fiche » = page de valeurs du site Smith College ou MINTS. Les lignes « **Corrigé** » disent ce qui a changé ; les constats d'avant restent, pour mémoire.
Indices dans l'ordre alpha, beta, gamma (ou omega, epsilon) ; delta = biréfringence la plus forte.

### quartz
- **Vu dans un atlas (2 janvier 2027) : conforme, rien changé.** [MINTS](https://mints.uwc.ac.za/mints/serieslist.php?id=1475482917), 9 lames : golfes, doubles pyramides des rhyolites, grès, quartzite, calcédoine.
- **Corrigé (31 décembre 2026).** Golfes de corrosion : chenaux arrondis, creusés de l'extérieur, pour les cristaux à faces des laves. Clé du catalogue `crystal.gulfs` (part des cristaux touchés, 0 par défaut car un quartz de filon n'en a pas) ; la roche `rhyolite` s'en sert, et son quartz a maintenant ses doubles pyramides. Comparé à l'œil aux lames de MINTS citées plus bas.
- **Repris (31 décembre 2026).** Les golfes ressemblaient à des trous ronds. Ils sont maintenant plus courts, ouverts au bord, évasés à l'entrée et tordus : réglages `gulf_depth`, `gulf_width`, `gulf_bend`. Quelques-uns restent fermés sur l'image : la lame coupe alors le chenal en travers, comme dans les vraies lames. Jugé à l'œil.
- **Corrigé (30 décembre 2026).** Avec `habit: crystal`, double pyramide à six faces {101} et {011}, à 51,8° de c d'après la maille, et prisme court (commit 2b833b7). Clé `free_faces` : un quartz `anhedral` garde sa forme quelconque, donc le granite, la charnockite et la rhyolite n'ont pas bougé ; seul `sulfide_ore` change.
- **Validé.** Indices 1,5442 et 1,5533, uniaxe positif, delta 0,009 ; publié 1,544 et 1,553, delta 0,009 ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/quartz/quartz.html), [MINTS](https://mints.uwc.ac.za/mints/view.php?id=1475482917)). Pas de clivage : conforme. Teinte la plus haute à 30 µm : blanc du premier ordre, à peine jaune.
- **Faux.** Avec `habit: crystal`, le catalogue n'a aucune face : le grain est un cube. Publié : bipyramides hexagonales dans les rhyolites et dacites (MINTS), vues à l'œil dans plusieurs [lames](https://mints.uwc.ac.za/mints/serieslist.php?id=1475482917), souvent rongées par des golfes. Les grains sans faces propres (granite, grès) ne sont pas touchés.

### plagioclase
- **Vu dans deux atlas (2 janvier 2027, soir) : conforme, rien changé.** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) (diorite, dacite) et [A. Strekeisen](https://www.alexstrekeisen.it/english/pluto/plagioclase.php) (gabbro, monzodiorite) : bandes noires et blanches nettes, de largeurs inégales, zones. Nos plagioclases vers An55 en ont la même allure ; vers An20, peu de contraste, comme attendu.
- **Lames vues : 6**, lumière croisée : [granite S339 16](https://www.virtualmicroscope.org/content/s339-16-granite), [granite S339 23](https://www.virtualmicroscope.org/content/s339-23-granite), [granite de Lundy](https://www.virtualmicroscope.org/content/granite-lundy), [gabbro S339 17](https://www.virtualmicroscope.org/content/s339-17-gabbro), [gabbro à deux pyroxènes I13](https://www.virtualmicroscope.org/content/i13-gabbro-two-pyroxene-gabbro), [gabbro à olivine 88486](https://www.virtualmicroscope.org/content/88486-olivine-gabbro). Macles en bandes inégales et zones concentriques : même allure, rien changé.
- **Corrigé (31 décembre 2026).** L'orientation optique n'est plus une estimation : ce sont les angles d'Euler mesurés par Burri, Parker et Wenk (1967), relus dans la thèse de H. E. Wolfe, *Optical and X-ray study of the low plagioclases*, Virginia Tech, 1976, tables 5 à 7 ([notice](http://hdl.handle.net/10919/43228)). Wolfe retrouve les mêmes valeurs à environ 2° sur 24 cristaux. La table 7 est dans une autre convention : elle a été ramenée à celle de la table 5 par le calcul (écart moyen 1,1°).
- **Validé, par une source indépendante.** Extinction maximale des macles de l'albite, lue sur l'image, contre la courbe de Michel-Lévy ([Buffalo](https://www.nsm.buffalo.edu/courses/gly206/PlagioclaseComposition.pdf)) : An0 17° pour 20°, An10 12° pour 12,5°, An20 2° pour 1°, An30 15° pour 13°, An40 22° pour 21°, An50 27° pour 27,5°, An60 32° pour 33°, An70 42° pour 39°. Aussi : bytownite An85 mesurée par Wenk (24,5°, 37°, -4,5°), la nôtre 25°, 36°, -4° ([article](https://seismo.berkeley.edu/~wenk/TexturePage/Publications/1968-Bytownite-AMin.pdf)). Tests : `tests/test_minerals.py`.
- **À savoir.** Vers An20, les macles de l'albite s'éteignent presque ensemble : dans un granite, il est normal qu'elles soient peu contrastées. Pas un défaut.
- **Reste.** Le dernier point, l'anorthite pure, est prolongé et non mesuré. Le plan des macles du péricline ne change pas encore avec la composition. Seuls les plagioclases de basse température sont décrits : ceux des laves diffèrent un peu.
- **Validé.** An30 : 1,5447 / 1,5482 / 1,5522, delta 0,0075 ; publié 1,527-1,577 / 1,531-1,585 / 1,534-1,590, delta 0,007-0,013 ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/plagioclase/plagioclase.html), [MINTS](https://mints.uwc.ac.za/mints/view.php?id=1580932631)). Clivages {001} parfait et {010} à environ 94° : conformes.
- **Avant la correction.** L'orientation était une estimation : la courbe d'extinction montait dans le bon sens, mais jusqu'à 7° trop bas vers An100.

### orthoclase
- **Vu dans deux atlas (2 janvier 2027, soir).** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) et [A. Strekeisen](https://www.alexstrekeisen.it/english/pluto/perthite.php) : macle en deux moitiés et poussière brune conformes. **Reste faible :** les veines d'albite (perthite) y font 10 à 50 µm de large, tressées et irrégulières ; les nôtres sont droites et fines (4 µm). Les élargir ne suffit pas, il faut un autre dessin.
- **Lames vues : 3** : [granite de Lundy](https://www.virtualmicroscope.org/content/granite-lundy), [granite S339 16](https://www.virtualmicroscope.org/content/s339-16-granite), [granite S339 23](https://www.virtualmicroscope.org/content/s339-23-granite), lumière naturelle et croisée. Grands cristaux gris, lamelles de perthite, poussière brune : même allure, rien changé. Les vrais ont des contours bien plus découpés.
- **Validé.** 1,518 / 1,5235 / 1,525, delta 0,007, 2V 55° ; publié 1,520 / 1,525 / 1,527, delta 0,005-0,007, 2V surtout 60-65° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/orthoclase/orthoclase.html)) ; le catalogue cite 35-75° pour le Handbook. Z selon b, X à 10° de a (publié 5° à 14°) : conforme.
- **Corrigé (31 décembre 2026).** Nuages bruns larges, aux bords flous, allongés selon le cristal, avec des parties intactes ; réglages `cloud` (`patch_um`, `patch_stretch`, `patch_fray`). Vaut pour tous les feldspaths. Jugé à l'œil avec la photo de `references/granite`. La roche `granite` avait en plus des taches de léopard, venues de ses propres réglages : corrigées.
- **Avant la correction.** Altération en petits points réguliers, comme un pelage. Dans la photo de `references/granite`, ce sont des nuages bruns irréguliers, avec des bords flous et des parties intactes.

### microcline
- **Lames vues : 3** pour le quadrillage, lumière croisée : [granite S339 16](https://www.virtualmicroscope.org/content/s339-16-granite), [granite S339 23](https://www.virtualmicroscope.org/content/s339-23-granite), et la microcline de l'atlas d'[Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) : quadrillage inégal, par plages, comme le nôtre. Rien changé.
- **Validé.** 1,518 / 1,5218 / 1,525, delta 0,007, 2V 84° ; publié 1,514-1,526 / 1,518-1,530 / 1,521-1,533, delta 0,005-0,008, 2V 65-88° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/microcline/microcline.html)). Extinction à 15° sur {001} : 18° dans la fiche, conforme à trois degrés près.
- **Corrigé (31 décembre 2026).** Deux séries de lamelles qui s'amincissent, l'une dominant ici et l'autre là ; largeur 5 à 13 µm. Comparé aux photos de [Chapel Hill](https://geolab.unc.edu/Petunia/minerals/microcline.X.html), qui porte une échelle, et de [Perkins](https://sites.und.edu/dexter.perkins/opticalmin/kspar.htm). Les lamelles du péricline suivent maintenant la section rhombique, à 100° de l'axe a sur (010), et non plus le plan (100).
- **Avant la correction.** Le quadrillage couvrait tout le grain avec la même force. Dans les vraies lames, il est inégal, par plages, avec des fuseaux de largeurs diverses.

### muscovite
- **Repris (2 janvier 2027, soir).** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) et [A. Strekeisen](https://www.alexstrekeisen.it/english/meta/muscovite.php) : traits de clivage fins, droits et espacés (20 à 50 µm), visibles aussi entre polariseurs croisés. Les nôtres, tous les 10 µm, se fondaient en gris. Un trait tous les 16 µm, plus net. Couleurs conformes : roses, bleues, jaunes selon le grain.
- **Lames vues : 3**, lumière naturelle et croisée : [granite à deux micas I04](https://www.virtualmicroscope.org/content/i04-granite-two-mica-granite-walshs-quarry-dublin), [micaschiste de Mull M11](https://www.virtualmicroscope.org/content/m11-mica-schist-isle-mull), [granite à deux micas d'Aberdeen](https://www.virtualmicroscope.org/content/two-mica-granite-aberdeen).
- **Corrigé (2 janvier 2027).** Clivage trop pâle : par la tranche, les vraies sont rayées de traits fins et serrés (10 µm au lieu de 15, plus marqués). À plat, presque invisibles comme le quartz : conforme.
- **Validé.** 1,558 / 1,5935 / 1,598, delta 0,040, 2V 38° ; publié 1,552-1,576 / 1,582-1,615 / 1,587-1,618, delta 0,036-0,049, 2V 28-47° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/muscovite/muscovite.html)). Z selon b, allongement positif, extinction droite et mouchetée : conformes.

### biotite
- **Repris (2 janvier 2027, après-midi), variétés de couleur.** Deux lames de plus, à l'atlas d'[Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) : l'une brun-olive à presque noire, l'autre brun-rouge à orange (riche en titane). Une seule teinte pour toutes les biotites était faux. Le catalogue garde la brune par défaut et gagne les variétés `red` et `green`, au choix par `phases.color.variety` ; `vary` en tire aussi. **Honnêteté :** la verte vient des mots des fiches, aucune lame verte n'a été vue.
- **Lames vues : 4**, lumière naturelle et croisée : [granite S339 16](https://www.virtualmicroscope.org/content/s339-16-granite), [granite S339 23](https://www.virtualmicroscope.org/content/s339-23-granite), [granite de Lundy](https://www.virtualmicroscope.org/content/granite-lundy), [tonalite FD-13](https://virtualmicroscope.org/content/fd-13-tonalite).
- **Corrigé (2 janvier 2027).** Brun trop orange. Rapporté au quartz voisin, le brun le plus sombre vaut 0,50 / 0,36 / 0,26 à 0,24 / 0,20 / 0,16, le plus clair 0,8 / 0,75 / 0,68. Nos teintes sont plus brunes, moins orange. Nos feuillets finissaient tous en pointe : les vrais finissent souvent coupés ou déchirés (`mica.wedge_blunt` 2,6 → 4,5, tous les micas) ; biotite un peu plus mince (0,24 → 0,21).
- **Validé.** 1,580 / 1,634 / 1,635, delta 0,055, 2V 12° ; publié 1,522-1,625 / 1,548-1,672 / 1,549-1,696, delta 0,03-0,07, 2V 0-25° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/biotite/biotite.html)). La plus sombre quand le clivage est parallèle au polariseur : conforme, vu sur la planche. Vue à plat : presque éteinte, conforme.
- **Reste.** Couleurs tirées des mots des fiches, pas mesurées.

### chlorite
- **Lames vues : 2 de plus (2 janvier 2027)**, atlas d'[Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) : une chlorite riche en fer (bleu ardoise entre polariseurs croisés, voir `penninite`) et une riche en magnésium (brune). **Corrigé** : variété `brown`, avec ses propres indices (1,580 / 1,583) et sa dispersion, réglés pour donner ce brun ; estimés, pas mesurés.
- **Lames vues : 2** : [schiste vert M15](https://www.virtualmicroscope.org/content/m15-greenschist-horn-head-donegal) (naturelle et croisée), [schiste à chloritoïde, Arran](https://www.virtualmicroscope.org/content/chloritoid-schist-arran) (de loin). Il en manque une.
- **Corrigé (2 janvier 2027).** Vert trop pâle et trop jaune. Rapporté au fond clair : 0,36 / 0,46 / 0,38 dans le sens sombre, 0,85 / 0,84 / 0,71 dans l'autre. Nos teintes sont posées entre les deux, car le fond de cette lame est gris.
- **Corrigé (30 décembre 2026).** Vert dans le plan des feuillets (X = Y), Z plus pâle (commit 9453bed). Revérifié sur l'image : la plus verte quand le clivage est parallèle au polariseur, même couleur à plat quand la platine tourne. Les couleurs propres à `basalt` et `lithic_sandstone` sont permutées de la même façon.
- **Validé.** Indices 1,580 / 1,5804 / 1,588, delta 0,008, positive ; publié 1,571-1,588 / 1,571-1,588 / 1,576-1,597 ([Handbook, clinochlore](https://www.handbookofmineralogy.org/pdfs/clinochlore.pdf)).
- **Faux.** Raylith : X pâle, Y et Z verts, alors que Z est perpendiculaire aux feuillets. La chlorite devient donc verte quand le clivage est perpendiculaire au polariseur, et change de couleur vue à plat. Publié : pour une chlorite positive, X et Y absorbent pareil, et plus que Z ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1581095375)). Le vert doit être dans le plan des feuillets, comme pour la biotite. L'ordre « X pâle, Y et Z verts » est celui des chlorites négatives.
- **Attention.** La fiche du Handbook donne un seul ordre pour les deux signes : c'est l'origine probable de l'erreur.

### penninite
- **Lame vue : 1**, chlorite riche en fer d'[Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>). Il en manque deux.
- **Corrigé (2 janvier 2027).** Notre bleu était un bleu de cobalt, éclatant. Le vrai est un bleu ardoise, le « bleu de Berlin » des livres. Dispersion des indices revue, estimée d'après cette photo.
- **Corrigé (31 décembre 2026).** Rien à changer : une deuxième source ouverte confirme le comportement choisi. Les chlorites négatives sont isotropes vers les grandes longueurs d'onde et paraissent bleues, les positives brunes ; le passage est à beta 1,630 ([Canadian Mineralogist 22, 269, 1984](https://rruff.info/doclib/cm/vol22/CM22_269.pdf)). Aucune source lue ne donne la biréfringence en nombre.
- **Corrigé (30 décembre 2026).** Trois sources disent maintenant la même chose : une chlorite bleue est **négative** et d'allongement lent (Albee, *American Mineralogist* 47, 851, 1962, [article](https://msaweb.org/AmMin/AM47/AM47_851.pdf), Saggerson et Turner, Smith). X est donc perpendiculaire aux feuillets, indice moyen 1,630 (là où Albee place le changement de signe), un peu de fer dans la formule (commit 9453bed). Le nom « pennine » reste ambigu : Deer et al. la classent positive. Biréfringence et dispersion restent des estimations, réglées pour donner le bleu.
- **Faux.** Même inversion des couleurs que la chlorite.
- **À retoucher.** Raylith la dit positive et bleue. Les chlorites à teinte bleue anormale sont d'ordinaire d'allongement lent, donc négatives ; les positives donnent du brun (Saggerson et Turner, *Mineralogical Magazine* 46, 1982, [article](https://rruff.info/doclib/MinMag/Volume_46/46-341-469.pdf) ; même avis chez [Smith](https://www.science.smith.edu/geosciences/petrology/petrography/chlorite/chlorite.html)). Le même article classe pourtant la pennine parmi les positives, d'après Deer et al. : les sources ne sont pas d'accord, à trancher avec une troisième.

### olivine
- **Vu dans un atlas (2 janvier 2027, soir) : conforme, rien changé.** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>), basalte : incolore, bord noir, rose vif du deuxième ordre ; moins craquelée que les nôtres, comme souvent dans une lave.
- **Lames vues : 3** : [gabbro à olivine 88486](https://www.virtualmicroscope.org/content/88486-olivine-gabbro) (naturelle et croisée), [gabbro à olivine de Huntly](https://www.virtualmicroscope.org/content/olivine-gabbro-huntly) (de loin), [dunite de Norvège](https://virtualmicroscope.org/node/976) (le 1er janvier).
- **Corrigé (2 janvier 2027).** Filet de cassures plus serré, à petites mailles fermées : c'est ce qu'on voit d'abord dans la lame 88486.
- **Validé.** Fo85 : 1,664 / 1,682 / 1,701, delta 0,0375 ; publié 1,635-1,827 / 1,651-1,869 / 1,670-1,879, delta 0,035-0,052 ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/olivine/olivine.html)). X selon b, Y selon c, Z selon a : conforme. Teintes du deuxième ordre, violet au plus haut à 30 µm.
- **À l'œil.** Cassures courbes et relief fort : bons.

### orthopyroxene
- **Vu dans un atlas (2 janvier 2027, soir) : conforme, rien changé.** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) : gris-beige, cassures en travers, jaune à orangé du premier ordre.
- **Lames vues : 3** : [gabbro à deux pyroxènes I13](https://www.virtualmicroscope.org/content/i13-gabbro-two-pyroxene-gabbro), l'autre pyroxène de [gabbro S339 17](https://www.virtualmicroscope.org/content/s339-17-gabbro), et l'hypersthène de la [granulite à deux pyroxènes M24](https://www.virtualmicroscope.org/content/m24-two-pyroxene-granulite-lewisian-comple-scotland), naturelle et croisée.
- **Vu (2 janvier 2027), rien changé.** Dans M24, rapporté au plagioclase, il va de 0,82 / 0,78 / 0,71 à 0,68 / 0,61 / 0,55 : plus brun et plus sombre que les deux gabbros, sans doute plus riche en fer. Nos teintes restent entre les trois. Gris à jaune du premier ordre : conforme.
- **Corrigé (2 janvier 2027).** Rose et vert trop colorés : les vrais sont presque gris (0,87 / 0,85 / 0,82 à 0,75 / 0,73 / 0,71). Cassures plus nombreuses, clivage moins serré.
- **Corrigé (31 décembre 2026).** Deux clivages fins {210} et de rares cassures. Les gros tirets noirs, réglés sur une charnockite très fissurée, sont passés dans la recette `charnockite`, qui garde son aspect.
- **Validé.** En70 : 1,685 / 1,693 / 1,696, delta 0,0116 ; publié 1,649-1,768 / 1,653-1,770 / 1,657-1,788, delta 0,007-0,020 ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/orthopyroxene/opx.html)). X selon b, Y selon a, Z selon c, extinction droite, clivages {210} presque à angle droit, rose pâle à vert pâle : conformes.
- **À l'œil.** Seul dans la résine, ses clivages sont des tirets noirs très épais. Réglés sur une photo de charnockite très fissurée : trop forts pour un cristal ordinaire.

### augite
- **Repris (2 janvier 2027, soir).** Trois lames de plus : [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) (dolérite), [A. Strekeisen](https://www.alexstrekeisen.it/english/pluto/clinopyroxene.php) (enclave des Vulsini, foïdolite). Clivages nets et noirs sur tout le grain ; les nôtres étaient pâles et par plages. Corrigé : lignes plus larges, sans plages vides. Variétés ajoutées : `brown` (beige, dolérite) et `green` (olive, roches alcalines), teintes posées à l'œil.
- **Lames vues : 3** : [gabbro à deux pyroxènes I13](https://www.virtualmicroscope.org/content/i13-gabbro-two-pyroxene-gabbro), [gabbro S339 17](https://www.virtualmicroscope.org/content/s339-17-gabbro), [gabbro à olivine 88486](https://www.virtualmicroscope.org/content/88486-olivine-gabbro), lumière naturelle et croisée.
- **Corrigé (2 janvier 2027).** Un peu trop claire : 0,79 / 0,78 / 0,77 de la lumière du plagioclase voisin dans I13. Gris à peine brun, clivage un peu plus marqué.
- **Corrigé (31 décembre 2026).** Même correction ; les gabbros copiés sur photo gardent leurs traits dans leurs propres recettes.
- **Validé.** 1,688 / 1,6914 / 1,714, delta 0,026, 2V 43°, Z à 42,5° de c ; publié : alpha 1,688-1,712, gamma 1,713-1,737, delta 0,021-0,030, Z à 39-48° de c ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/augite/Augite.html)). Clivages à 87°, section à huit côtés : conformes.
- **À noter.** Beta et 2V sortent de la fiche Smith (1,701-1,717 et 55-65°), mais sont dans les bornes du Handbook citées au catalogue (1,672-1,741 et 25-61°).
- **À l'œil.** Traits de clivage trop gras, comme l'orthopyroxène.

### hornblende
- **Repris (2 janvier 2027, après-midi), variétés de couleur.** Deux lames de plus, atlas d'[Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) : une verte (vert pâle, olive, vert bleuté) et une brune. Notre verte retrouve un peu de vert bleuté dans un sens ; variété `brown` ajoutée, au choix par `phases.color.variety`.
- **Lames vues : 3** : [tonalite FD-13](https://virtualmicroscope.org/content/fd-13-tonalite) (naturelle et croisée), [amphibolite M01](https://www.virtualmicroscope.org/content/m01-amphibolite-lough-nagilly-donegal) (naturelle), [amphibolite à épidote M02](https://www.virtualmicroscope.org/content/m02-epidote-amphibolite-mayo) (naturelle et croisée).
- **Corrigé (2 janvier 2027).** Vert trop vif. Rapporté au quartz voisin : 0,47 / 0,53 / 0,37 dans la tonalite, de 0,75 / 0,74 / 0,64 à 0,32 / 0,29 / 0,15 dans l'amphibolite. Nos teintes vont maintenant du beige verdâtre à l'olive sombre.
- **Validé.** 1,640 / 1,6547 / 1,666, delta 0,026, 2V 82°, Z à 18° de c ; publié 1,614-1,675 / 1,618-1,691 / 1,633-1,701, delta 0,019-0,026, 2V 52-85° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/hornblende/hornblende.html)), Z à 12-34° de c ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1581866915)). Clivages à 56° et 124°, section à six côtés {110} et {010}, X jaune pâle, Y vert, Z vert foncé : conformes.
- **Reste.** Macle simple {100}, assez courante : absente.

### epidote
- **Vu dans des atlas (2 janvier 2027) : conforme, rien changé.** [MINTS](https://mints.uwc.ac.za/mints/serieslist.php?id=1527714607), environ 9 roches, presque incolore à jaune verdâtre pâle, bords très marqués ; [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>), roses et verts vifs entre polariseurs croisés.
- **Revue de près (2 janvier 2027).** [amphibolite à épidote M02](https://www.virtualmicroscope.org/content/m02-epidote-amphibolite-mayo), lumière naturelle et croisée : petits grains serrés, très sombres au bord, presque incolores. Jaune un peu pâli.
- **Lames vues : 2 seulement**, de loin, en lumière naturelle : [amphibolite à épidote, Mayo](https://www.virtualmicroscope.org/content/m02-epidote-amphibolite-mayo) (presque incolore, petits grains) et [skarn de Shap](https://www.virtualmicroscope.org/content/garnet-epidote-skarn) (jaune olive, par taches). Les deux teintes sont dans l'étendue de la nôtre : rien changé. À revoir de près, avec une troisième.
- **Corrigé (31 décembre 2026).** Couleur par taches (`crystal.color_drift`), presque incolore à jaune-vert. Jugé à l'œil.
- **Corrigé (30 décembre 2026).** Allongée selon b, section à six côtés {001}, {100}, {-101} ; clivage {001} net, {100} faible ; teinte plus pâle, Y > Z > X (commit 9453bed). Extinction droite sur la longueur : vérifiée. Reste la couleur par taches.
- **Validé.** 1,725 / 1,7462 / 1,760, delta 0,035, 2V 77° ; publié 1,715-1,751 / 1,725-1,784 / 1,734-1,797, 2V 64-90° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/epidote/epidote.html)). Y selon b, X près de c, Z près de a : conforme.
- **Faux, forme.** Raylith l'allonge selon c. Publié : allongée selon b, section à six côtés, extinction droite sur la longueur (Smith, [MINTS](https://mints.uwc.ac.za/mints/view.php?id=1527714607)).
- **Faux, clivage.** Raylith ne dessine que {100}, l'imparfait. Le clivage parfait est {001}.
- **À l'œil.** Couleur trop forte et trop unie. Dans les vignettes des [lames](https://mints.uwc.ac.za/mints/serieslist.php?id=1527714607), elle est presque incolore à jaune pâle, par taches, avec des bords très sombres. Absorption publiée : Y > Z > X.

### garnet
- **Repris (2 janvier 2027, soir).** Six lames de plus : [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>), [A. Strekeisen](https://www.alexstrekeisen.it/english/meta/garnet.php) (granulite, éclogite, micaschistes d'Écosse et de Sardaigne). Toutes montrent de longues cassures presque parallèles, qui traversent le grain, reliées par de plus courtes ; les nôtres étaient rares et courtes. Dessinées comme un plan de séparation lâche, plus des cassures plus serrées. Teinte : rose dans l'éclogite, presque grise dans les granulites et les schistes, d'où la variété `pale`. Pas dessiné : les couronnes de poussière des grenats d'Écosse.
- **Peu d'inclusions par défaut (TONY, 1er janvier 2027).** Sans la clé `inclusions`, il n'y en a aucune. Écrite sans `share`, elle en met 5 % (15 % avant). Micaschiste 12 → 5 %, amphibolite 16 → 5 %. C'est un choix de présentation : les vrais grenats vont de limpides à criblés, souvent au cœur seulement ([Oxford](https://users.earth.ox.ac.uk/~davewa/learning/metpet1/tex/1tex15.html)).
- **Lames vues : 5**, en lumière naturelle et entre polariseurs croisés : [Glen Clova](https://www.virtualmicroscope.org/content/staurolite-schist-glen-clova), [Leicester 110245](https://www.virtualmicroscope.org/content/110245-staurolite-garnet-schist), [Leeds 18](https://www.virtualmicroscope.org/content/leeds-18-garnet-mica-schist), [Leeds 12](https://virtualmicroscope.org/node/171) ; [Connemara M10](https://www.virtualmicroscope.org/content/m10-garnet-mica-schist-galway) de loin, en lumière naturelle seulement.
- **Corrigé (1er janvier 2027, soir).** Dans les cinq, les inclusions sont petites (20 à 60 µm), allongées et **couchées dans le même sens** ; les nôtres étaient rondes et en désordre. Nouvelle clé `phases.inclusions.aligned` (0,7 par défaut), grains plus minces (`inclusion.flat` 0,45). Cassures : peu nombreuses, longues, presque droites ; `fractures` 0,55 → 0,4 et plus espacées. Couleur gris rosé pâle : gardée.
- **Reste.** Les vrais grenats sont souvent presque ronds ; à Leeds 18 les inclusions tournent en spirale : pas fait.
- **Corrigé (1er janvier 2027).** Inclusions : nouvelle clé des recettes `phases.inclusions` (minéral, part du grain, taille, cœur). Chaque petit cristal a sa propre orientation, sa forme et son contour sombre ; leur part mesurée sur la lame est celle demandée, à 30 % près (test). Roches qui s'en servent : `mica_schist` (cœur criblé, bord limpide) et `amphibolite`. Comparé à l'œil au grenat de la [lame Leeds 12](https://virtualmicroscope.org/node/171). Reste : les inclusions ne sont pas alignées, alors que dans les vrais grenats elles dessinent souvent des traînées ou des spirales.
- **Corrigé (31 décembre 2026).** Rose plus pâle, cassures ouvertes par endroits au lieu d'un filet fermé.
- **Validé.** Indice 1,830, celui de l'almandin ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1499843819)). Isotrope, sans clivage, fractures, dodécaèdre {110} : conformes.
- **À l'œil.** Rose trop soutenu. Dans les [lames](https://mints.uwc.ac.za/mints/serieslist.php?id=1499843819) d'almandin, il est rose très pâle à presque gris. Souvent plein d'inclusions au cœur : absent chez nous. Les cassures en mailles fermées sont trop régulières.

### staurolite
- **Repris (2 janvier 2027, soir).** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/metamorphic-minerals-in-thin-section/>) et [A. Strekeisen](https://www.alexstrekeisen.it/english/meta/staurolite.php) : teintes conformes, du beige au jaune d'or. Les cassures y sont nombreuses, alors que les trois lames vues hier en montraient peu : un peu plus de cassures. Les vraies sont souvent criblées de quartz et d'opaques : clé `inclusions`, à demander.
- **Sources écrites sur les inclusions** : souvent si pleine de quartz qu'elle ressemble à un gruyère ([Perkins, Dakota du Nord](https://sites.und.edu/dexter.perkins/opticalmin/staurolite.htm)) ; pleine de minuscules quartz dans une lame d'[Oxford](https://users.earth.ox.ac.uk/~davewa/learning/metpet1/tex/1tex13.html).
- **Lames vues : 3 de près** ([Glen Clova](https://www.virtualmicroscope.org/content/staurolite-schist-glen-clova), [Leicester 110245](https://www.virtualmicroscope.org/content/110245-staurolite-garnet-schist) en lumière naturelle et croisée ; [Sardaigne](https://www.alexstrekeisen.it/english/meta/staurolite.php), vignettes), et [Connemara M10](https://www.virtualmicroscope.org/content/m10-garnet-mica-schist-galway) de loin.
- **Corrigé (1er janvier 2027, soir).** Le filet de craquelures était faux : dans les vraies lames, les cassures sont rares et courtes, et ce sont les petits quartz couchés dans le même sens qu'on voit d'abord. `fractures` 0,35 → 0,15 (la valeur n'avait pas de source). Jaune trop vif : mesuré sur deux captures, rapporté au quartz voisin, le jaune le plus fort vaut environ 0,87 / 0,82 / 0,70 ; couleurs pâlies. Contours rongés par les quartz du bord : bons avec `share: 0.28, size_um: 65`.
- **Reste.** Notre clivage se voit trop de près ; grains d'ilmenite tenus dans la staurotide : ils viennent des autres phases, pas de la clé.
- **Corrigé (1er janvier 2027).** Criblée de quartz avec `inclusions: { mineral: quartz, share: 0.25 }`. Aucune roche livrée ne contient de staurotide : à écrire dans sa recette. Jugé à l'œil, sans vraie lame en face ce jour-là.
- **Corrigé (1er janvier 2027).** Le refus d'un mauvais angle de croix dit maintenant 60 ou 90 degrés ; la maille du catalogue en donne 59 et 89.
- **Validé.** 1,739 / 1,7449 / 1,752, delta 0,013, 2V 85° ; publié 1,739-1,747 / 1,745-1,753 / 1,752-1,761, delta 0,009-0,015, 2V 81-90° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/staurolite/staurolite.html)). X selon b, Y selon a, Z selon c ; incolore, jaune pâle, jaune d'or ; six côtés ; croix à 60° et 90° ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1528142336)) : conformes.
- **Reste.** Grains criblés de quartz : très courants dans les vraies lames, absents chez nous.

### kyanite
- **Repris (2 janvier 2027, soir).** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/metamorphic-minerals-in-thin-section/>) et [A. Strekeisen](https://www.alexstrekeisen.it/english/meta/kyanite.php) (gneiss) : lames rayées en long, serré, et cassées en travers par de gros traits noirs. Clivage {100} tous les 24 µm au lieu de 45, plus marqué ; les deux autres aussi. Reste : les vraies ont les bouts arrondis, les nôtres des angles vifs.
- **Lames vues : 3** : [gneiss Leicester 23157](https://www.virtualmicroscope.org/content/23157-kyanite-biotite-gneiss) et lame Glasgow 111256 du [manuel des minéraux](https://www.virtualmicroscope.org/teaching-resources/manual-of-minerals/minerals), en lumière naturelle et croisée ; [S339 24](https://www.virtualmicroscope.org/content/s339-24-kyanite-schist), de loin.
- **Corrigé (1er janvier 2027, soir).** Nos disthènes étaient couverts d'un quadrillage fin. Dans les vraies lames, on voit d'abord des cassures sombres en travers de la lame, tous les 0,1 à 0,5 mm, et quelques clivages en long ; le reste est uni. Clivages espacés (20 → 45 µm, 40 → 110 µm), cassure {001} ouverte et sombre. Gris à jaune pâle du premier ordre : conformes ; une lame trop épaisse montre du bleu.
- **Reste.** Les vraies cassures s'ouvrent par endroits et sont bien plus larges.
- **Corrigé (30 décembre 2026).** Lame aplatie sur {100}, clivages {100} et {010}, cassure {001} plus espacée, macle {100} (commit 9453bed). Extinction à 30° sur {100} : revérifiée par le calcul de l'image. **À noter :** la maille du Handbook met les deux clivages à 74°, la fiche écrit 79° ; le moteur suit la maille.
- **Validé.** 1,713 / 1,7217 / 1,728, delta 0,015, 2V 80° ; publié 1,710-1,718 / 1,719-1,725 / 1,724-1,734, delta 0,012-0,016, 2V 78-84° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/kyanite/kyanite1.html)). Extinction à 30° sur {100} : conforme ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1509199710)).
- **Faux.** Il manque le clivage {010} (à 79° du premier), la cassure {001} et la macle {100}. La section est carrée au lieu d'être une lame aplatie sur {100}.
- **À l'œil.** Dans les [lames](https://mints.uwc.ac.za/mints/serieslist.php?id=1509199710), le réseau serré de deux clivages est ce qu'on voit en premier.

### sillimanite
- **Repris (2 janvier 2027, soir).** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/metamorphic-minerals-in-thin-section/>) et [A. Strekeisen](https://www.alexstrekeisen.it/english/meta/sillimanite.php) (granulite) : clivage diagonal net dans les sections carrées, prismes cassés en travers. Les nôtres un peu trop propres : clivage et cassures renforcés. Couleurs conformes, du jaune orangé au bleu selon l'épaisseur.
- **Lames vues : 3** : [cornéenne à sillimanite et biotite](https://www.virtualmicroscope.org/content/sillimanite-biotite-hornfels) (de loin, naturelle), [gneiss de Harris](https://www.virtualmicroscope.org/content/sillimanite-gneiss-isle-harris) (naturelle et croisée) et la lame 111256 du manuel des minéraux.
- **Reste (2 janvier 2027).** Les vraies sont surtout des gerbes d'aiguilles très fines, mêlées à la biotite ; les nôtres sont des prismes séparés. Rien changé.
- **Corrigé (30 décembre 2026).** Prisme {110} long et fin, clivage {010} sur une diagonale, cassures en travers (commit 9453bed). D'après la maille, le losange est presque un carré (angles de 88,5° et 91,5°) : [Perkins](https://sites.und.edu/dexter.perkins/opticalmin/sillimanite.htm) décrit aussi une section carrée, fendue sur sa diagonale.
- **Validé.** 1,658 / 1,659 / 1,679, delta 0,021, 2V 25° ; publié 1,653-1,661 / 1,657-1,662 / 1,672-1,683, delta 0,018-0,022, 2V 20-30° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/sillimanite/sillimanite.html)). X, Y, Z selon a, b, c : conforme.
- **Faux.** De bout, Raylith donne un carré fendu parallèlement à un côté. Publié : losange, clivage {010} parallèle à la grande diagonale ([Strekeisen](https://www.alexstrekeisen.it/english/meta/sillimanite.php), Smith). Vu aussi dans les [lames](https://mints.uwc.ac.za/mints/serieslist.php?id=1509194028).
- **À retoucher.** Trop trapue : prismes longs et fins, ou fibres.

### andalusite
- **Vu dans deux atlas (2 janvier 2027, soir) : conforme, rien changé.** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/metamorphic-minerals-in-thin-section/>) et [A. Strekeisen](https://www.alexstrekeisen.it/english/meta/andalusite.php) : incolore à rose très pâle, carrés, gris du premier ordre. Les vraies sont souvent pleines d'inclusions alignées : clé `inclusions.aligned`.
- **Lames vues : 2** : [cornéenne de Clooney](https://www.virtualmicroscope.org/content/m20-andalusite-hornfels-clooney-donegal) (naturelle et croisée), [cornéenne à cordiérite](https://www.virtualmicroscope.org/content/andalusite-cordierite-hornfels) (de loin), [Skiddaw SKID3](https://www.virtualmicroscope.org/content/skid3) (naturelle et croisée, 2 janvier 2027 : cristaux carrés, presque incolores, cassures irrégulières, blanc à gris du premier ordre ; conforme).
- **Corrigé (2 janvier 2027).** Cassures un peu plus nombreuses. Sections presque carrées, gris du premier ordre, presque incolore : conformes.
- **Reste.** Dans la lame de Clooney, les cristaux ont un bord altéré en mica fin ; dans celle de Skiddaw, des plages grises pleines de petits grains sombres : pas fait.
- **Corrigé (30 décembre 2026).** Prisme {110} presque carré, deux clivages {110}, extinction selon les diagonales, rose à peine visible (commit 9453bed). Revérifié sur l'image.
- **Validé.** 1,632 / 1,6386 / 1,643, delta 0,011, 2V 78° ; publié 1,629-1,640 / 1,634-1,645 / 1,638-1,650, delta 0,009-0,013, 2V 71-88° ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/andalusite/andalusite.htm)). X selon c, Y selon b, Z selon a, allongement négatif : conforme.
- **Faux.** Raylith met les faces sur {100} et {010}, avec un clivage {100}. Publié : prisme {110} et deux clivages {110} presque à angle droit, extinction **symétrique** de bout ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1509189108), Smith). Chez nous elle s'éteint parallèlement aux côtés : tout est tourné de 45°.
- **À l'œil.** Rose trop présent : le plus souvent incolore ([lames](https://mints.uwc.ac.za/mints/serieslist.php?id=1509189108)).

### tourmaline
- **Repris (2 janvier 2027, soir).** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/metamorphic-minerals-in-thin-section/>) et [A. Strekeisen](https://www.alexstrekeisen.it/english/meta/tourmaline.php) (Sardaigne, Elbe) : zones de couleur, sections arrondies, brun pâle et brun foncé selon le sens : conformes. Les prismes sont cassés en travers comme une pile : ajouté.
- **Revue de près (2 janvier 2027).** Veine de Trethurgy et luxullianite, lumière naturelle et croisée. Bleu-gris 0,65 à 0,71 / 0,67 à 0,73 / 0,68 à 0,73, beige 0,77 / 0,77 / 0,76, doré 0,69 / 0,63 / 0,56 : nos couleurs sont dans l'étendue. Reste : gerbes d'aiguilles de la luxullianite.
- **Lames vues : 3** en lumière naturelle, à l'échelle de la lame : [veine de Trethurgy](https://www.virtualmicroscope.org/content/tourmaline-vein-granite-trethurgy-25), [luxullianite de Conce Moor](https://www.virtualmicroscope.org/content/luxullianite-conce-moor-202), [schorl, Leicester 119733](https://www.virtualmicroscope.org/content/119733-tourmaline-schorl). Pas encore de près ni entre polariseurs croisés.
- **Corrigé (1er janvier 2027, soir).** Nos tourmalines étaient orange vif et vert olive. Les vraies sont brun clair et gris-bleu. Mesuré sur deux captures, rapporté au quartz voisin : brun 0,59 / 0,50 / 0,36, bleu 0,57 / 0,60 / 0,60. Couleur de base posée entre les deux ; les bandes (`color_zones`) donnent le brun et le bleu.
- **Corrigé (31 décembre 2026).** Section en triangle bombé : prisme à trois faces {100} et prisme hexagonal {110} (nouveau plan `trigon_deg`). Bandes de couleur parallèles aux faces, brunes à bleu-vert (`crystal.color_zones`). Contraste jugé à l'œil.
- **Validé.** 1,6655 et 1,6425, delta 0,023 ; publié 1,631-1,698 et 1,610-1,675, delta 0,015-0,035 ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1475485020)). La plus sombre quand sa longueur est perpendiculaire au polariseur : conforme.
- **Attention.** La page Smith donne les deux indices inversés, ce qui contredit son propre signe négatif. Ne pas la suivre.
- **À l'œil.** Brun-olive de bout, presque incolore couchée : bon ([lames](https://mints.uwc.ac.za/mints/serieslist.php?id=1475485020)). Il manque les sections en triangle bombé et les zones de couleur bleues et brunes.

### zircon
- **Lame vue : 1**, [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>), lumière naturelle et croisée : bords très noirs, zones concentriques, couleurs du troisième ordre. Même allure. Il en manque deux.
- **Validé.** 1,925 et 1,984, delta 0,059 ; publié 1,920-1,960 et 1,967-2,015, delta 0,036-0,065 ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/zircon/zircon.html)). Prisme et pyramides, allongement lent : conformes.
- **À noter.** Pour un zircon frais, la même fiche donne delta 0,036-0,053 : le nôtre est un peu au-dessus.

### apatite
- **Vu dans un atlas (2 janvier 2027) : conforme, rien changé.** [MINTS](https://mints.uwc.ac.za/mints/serieslist.php?id=1471458708), 4 roches, et [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) : incolore, hexagones, bouts arrondis, cassures en travers.
- **Validé.** 1,635 et 1,631, delta 0,004 ; publié 1,633-1,667 et 1,629-1,665, delta 0,001-0,007 ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/apatite/apatite.html)). Prisme hexagonal, allongement négatif, gris du premier ordre : conformes.

### calcite
- **Repris (2 janvier 2027, après-midi) : trop terne.** TONY trouvait les minéraux corrigés « moins intéressants », et il avait raison pour celui-ci. Trente photos d'[A. Strekeisen](<https://www.alexstrekeisen.it/english/meta/calcite.php>), six roches de [MINTS](https://mints.uwc.ac.za/mints/serieslist.php?id=1473600915) dont le [marbre de Carrare](https://mints.uwc.ac.za/mints/view_series.php?id=1495979870) : la calcite est claire en lumière naturelle, et, à côté des gris, elle garde des roses, verts et bleus pâles ; ses macles se croisent souvent. Cause : réglée sur le seul Virtual Microscope, dont la lampe est sombre. **Corrigé** : gris plus clair (0,90 et 0,96), `light.cone` 0,12 → 0,08, deuxième série de macles de pression (`twin.strain_second`), plus de grains maclés.
- **Corrigé (2 janvier 2027), ciment et fossiles du calcaire.** Les grains du ciment, plus fins que la lame, montraient des points verts et roses. Les cristaux empilés dans l'épaisseur ajoutent maintenant leurs intensités, comme déjà les fibres des oolites ; il reste une légère irrégularité (`aggregate.uneven`, estimée). Nummulites refaites d'après la [lame du Säntis](https://mints.uwc.ac.za/mints/view_series.php?id=1496238129) : murs clairs et épais en spirale, croix noire, loges pleines de boue grise.
- **Lames vues : 3**, lumière naturelle et croisée : [marbre du Donegal](https://www.virtualmicroscope.org/content/marble-donegal), [calcaire de contact 13867](https://www.virtualmicroscope.org/content/contact-metamorphosed-limestone), [marbre à forstérite M05](https://www.virtualmicroscope.org/content/m05-forsterite-marble) (moitié basse teintée en rouge, à ne pas copier).
- **Corrigé (2 janvier 2027), lumière naturelle.** La nôtre était aussi blanche que le quartz. Les vraies sont gris-beige, plus sombres que le verre, et rayées serré. Ce gris n'est pas une absorption : c'est la lumière perdue sur la face polie rugueuse, forte dans le sens de l'indice 1,658, faible dans l'autre. Posé comme couleur de lame, 0,82 et 0,93, jugé à l'œil. Clivage tous les 24 µm au lieu de 35.
- **Corrigé (2 janvier 2027), polariseurs croisés.** Nos grains étaient roses et verts. Les vrais sont gris à crème ; seules quelques macles ont des teintes vives. Cause : le calcul prenait un faisceau parallèle. Un vrai condenseur envoie un cône de rayons, retardés chacun un peu autrement, et la couleur se perd. Nouveau réglage `light.cone` (0,12, estimé ; 0 rend l'ancien aspect ; l'ouverture de la caméra passe avant). Calcul exact pour un minéral à un axe, approché pour deux axes. Le quartz ne change pas, l'olivine et les micas à peine. Test : `tests/test_realism.py`.
- **Corrigé (31 décembre 2026).** Oolites : les fibres côte à côte retardent la lumière de tant de longueurs d'onde que leurs deux rayons n'interfèrent plus ; on additionne leurs intensités. La croix noire reste, les points colorés disparaissent. Fibres de 4 µm au lieu de 7. Les macles « en pointillés » de la planche venaient de la taille du pixel (4 µm) : à 2 µm, elles sont nettes et continues. Pas un défaut du minéral.
- **Repris (31 décembre 2026).** Il restait des points colorés dans plusieurs oolites. Fibres de 2 µm dans la recette : l'oolite devient gris-brun, unie, avec une croix noire nette. Une petite oolite coupée loin de son centre garde de faibles anneaux colorés. Une recette écrite avec des fibres plus grosses (`aggregate_um`) retrouve les points.
- **Corrigé (31 décembre 2026).** Une veine prend la forme de sa fissure, et un grain `anhedral` n'a pas de faces : depuis le 30 décembre, les veines de calcite recevaient par erreur les faces du rhomboèdre et leurs branches s'en détachaient. Le test qui le voit était sauté, faute de scipy : installer les outils de la liste `dev` avant de lancer `scripts/check.sh`.
- **Corrigé (30 décembre 2026).** Boue : le moteur prend la lumière moyenne d'un très grand nombre de cristaux tournés au hasard (formule exacte, sans tirage), et garde seulement un reste de points selon la taille des cristaux et la largeur du cône de lumière. Elle est gris-brun et presque unie, dans l'image de travail comme dans l'image enregistrée. Réglages `aggregate.mixed_nm` et `aggregate.cone`, estimés. Les minéraux peu biréfringents (argiles, quartz) gardent leurs points : aucune autre roche n'a changé. Cristaux à faces : rhomboèdre {104} (commit 2b833b7).
- **Validé.** 1,658 et 1,486, delta 0,172 ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/calcite/calcite.html)). Clivage en rhomboèdre et macles {018} : conformes ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1473600915)).
- **Validé par calcul, teintes vives.** Les verts et roses vifs du ciment des fossiles ne sont pas une erreur : pour des cristaux tournés au hasard, à 30 µm, 22 % ont un retard sous 2200 nm et 17 % une teinte vive ; les autres sont blanc cassé. Un cône de lumière réel les pâlit bien : fait le 2 janvier 2027 pour les grains, pas pour les amas de cristaux plus fins que la lame (`inside.aggregate_um`).
- **Faux, boue du calcaire.** Points multicolores entre polariseurs croisés. Force moyenne de la couleur dans `limestone` (écart entre rouge, vert et bleu, sur 255) : 73 dans l'image de travail du studio, 40 dans l'image enregistrée, 28 avec quatre fois plus de rayons. Donc un défaut de calcul, **présent aussi en pleine qualité**, plus faible. Cause : un pixel de 6 µm couvre une dizaine de colonnes de cristaux de 2 µm, et le moteur n'en regarde qu'une par rayon. Piste : moyenner la lumière de plusieurs tirages par rayon, selon la taille du pixel et celle des cristaux. Une vraie micrite est brun-gris et presque unie.
- **Faux.** Avec `habit: crystal`, cube au lieu d'un rhomboèdre.
- **À retoucher.** Sur la planche, certaines macles se dessinent en pointillés (lignes de petits points). Cause pas encore cherchée.

### lizardite
- **Lame vue : 1 de plus (2 janvier 2027)**, [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) : jaune-brun, fibres dorées entre polariseurs croisés. Les deux autres étaient presque incolores : les deux existent. **Corrigé** : variété `yellow`, pour la lizardite et l'antigorite.
- **Lames vues : 2** : [serpentinite de Slishwood](https://virtualmicroscope.org/content/m18-serpentinite-slishwood) (naturelle et croisée), [péridotite serpentinisée du Lizard](https://www.virtualmicroscope.org/content/serpentinised-peridotite-lizard) (naturelle). Il en manque une. Le site dit « serpentine », sans dire laquelle.
- **Corrigé (2 janvier 2027).** Trop verte. Les vraies sont presque incolores, beige à peine verdâtre (0,78 / 0,77 / 0,74 de la lumière du verre, contours sombres compris). Gris bleuté du premier ordre : conforme. Même correction pour l'antigorite.
- **Reste.** Dans les vraies, la serpentine forme un filet de mailles autour de restes d'olivine ; nos roches ne font que l'approcher.
- **Corrigé (30 décembre 2026).** Une seule couleur dans le plan des feuillets (commit 9453bed), vérifié à plat sous deux angles.
- **Validé.** 1,553 et 1,546, delta 0,007 ; groupe des serpentines : 1,529-1,595 à 1,537-1,604, delta 0,004-0,014 ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1582832922)).
- **Faux.** Cristal à un seul axe optique : dans le plan des feuillets, une seule couleur est possible. Raylith en donne deux (X différent de Y), si bien que le cristal vu à plat change de teinte quand la platine tourne. Il faut X = Y (vert) et Z pâle.

### antigorite
- **Corrigé (2 janvier 2027).** Presque incolore, comme la lizardite : mêmes deux lames.
- **Validé.** 1,5625 / 1,5671 / 1,568, delta 0,0055, X perpendiculaire aux feuillets ; publié alpha 1,538-1,567, beta 1,566 environ, gamma 1,545-1,574, delta 0,001-0,010 ([Smith](https://www.science.smith.edu/geosciences/petrology/petrography/serpentine/serpentine.html)).

### iddingsite
- **Lames vues : 3**, [IODP, expédition 330](https://publications.iodp.org/proceedings/330/104/104_f21.htm) et [suite](https://publications.iodp.org/proceedings/330/103/103_f32.htm), lumière naturelle : rouge orangé à brun-rouge.
- **Corrigé (2 janvier 2027).** Teinte un peu plus rouge, moins brune.
- **Corrigé (31 décembre 2026).** Indice dans le plan du clivage 1,763 : mesuré de 1,76 (peu altérée) à 1,885 (très altérée) par Gay et Le Maitre ([American Mineralogist 46, 92, 1961](https://msaweb.org/AmMin/AM46/AM46_92.pdf)), qui décrivent aussi le brun-rouge le plus fort le long du clivage, comme chez nous.
- **Corrigé (30 décembre 2026).** Une seule couleur dans le plan des feuillets, la plus sombre (commit 9453bed). Les valeurs restent estimées.
- **Faux.** Même impossibilité que la lizardite : X et Y doivent avoir la même couleur.
- **Pas vérifié.** Indices et couleurs estimés ; ce n'est pas un minéral, et MINTS n'a pas de fiche.

### sphalerite
- **Corrigé (2 janvier 2027).** Jaune orangé à brun-rouge, avec des zones de couleur dans un même grain et d'un grain à l'autre, comme la lame O4 et comme la blende rubanée du nord des Pennines (*Mineralogical Magazine* 55, 409 : bandes jaunes à brunes selon le fer). Variétés `pale` et `dark`. Toujours une seule lame en lumière transmise : les autres preuves sont des textes.
- **Lames vues : 1** en lumière transmise ([minerai O4](https://virtualmicroscope.org/content/o4-sphalerite-ore)), 2 en lumière réfléchie (la même et [Leicester 110172](https://www.virtualmicroscope.org/content/110172-sphalerite-galena-quartz)). La vraie va du jaune orangé au brun-rouge presque noir : la nôtre est une blende pauvre en fer. Teinte réglable depuis.
- **Corrigé (31 décembre 2026).** Dodécaèdre {110} et six clivages {110}, teinte plus pâle, brun jaune.
- **Validé.** Indice 2,369 ; publié 2,37 à 2,50 selon le fer ([MINTS](https://mints.uwc.ac.za/mints/view.php?id=1584293629)). Isotrope : conforme. Couleur publiée : incolore à jaune ou brun pâle ; la nôtre est un brun plus soutenu.
- **À retoucher.** Cube sans clivage. Publié : tétraèdre ou dodécaèdre, six clivages {110}.

### Minerais opaques, lumière réfléchie
- **Lumière transmise (2 janvier 2027).** [Union College](<https://muse.union.edu/hollochk/kurt-hollocher/petrology/igneous-minerals-in-thin-section/>) : noirs, à bords nets. Conforme.
- **Validé (31 décembre 2026).** Courbes de réflectance : relues une à une sur les fiches du *Handbook of Mineralogy* ([pyrite](https://www.handbookofmineralogy.org/pdfs/pyrite.pdf), [galena](https://www.handbookofmineralogy.org/pdfs/galena.pdf), et les autres à la même adresse), identiques (pour la pyrite et la galène, seulement une partie des longueurs d'onde a été relue). Puis comparées aux mesures d'un autre laboratoire, sur d'autres échantillons ([université polytechnique de Madrid](https://www.minasyenergia.upm.es/images/Investigacion/Laboratorios/LMA/Specular-Reflectance-DB.pdf)) : écart sous 3 points, pas plus que d'un échantillon à l'autre. Un test garde la comparaison.
- **Faux, corrigé.** `pyrite`, `galena` et `tennantite` avaient toutes la forme de l'octaèdre de la magnétite. Publié : pyrite en cubes, moins souvent en octaèdres ou pyritoèdres ; galène en cubes ; tennantite en tétraèdres (fiches ci-dessus ; [Craig et Vaughan, chapitre 7](https://msaweb.org/wp-content/uploads/2022/07/Craig_Vaughan_Chptr_07.pdf)). Nouveau mot du catalogue pour une face sans son opposée : `one_way`.
- **Manquait, ajouté.** Les triangles d'arrachement de la galène, qui la font reconnaître : tous tournés pareil dans un cristal, en rangées, absents si le cristal est coupé à plat (Craig et Vaughan, [chapitre 3](https://msaweb.org/wp-content/uploads/2022/07/Craig_Vaughan_Chptr_03.pdf) ; vus sur la [galène du Virtual Microscope](https://virtualmicroscope.org/content/galena-1)). Clé du catalogue `plucked`, réglages `plucked_*`. Leur nombre est jugé à l'œil.
- **Manquait, ajouté.** La dureté (Mohs, clé `hardness`) : les rayures du polissage marquent la galène, la chalcopyrite et la bornite, à peine la pyrite.
- **Faux, corrigé.** Les clivages sous la surface barraient la blende de larges traits noirs en lumière réfléchie : c'était une suite de mes clivages du 31 décembre. Seule la surface compte maintenant.
- **Reste.** Pas de lumière réfléchie entre polariseurs croisés, donc pas d'anisotropie des minerais. Pas de grains de chalcopyrite dans la blende, pas de lamelles d'exsolution dans la magnétite. Pas de patine sur la bornite.

## Roches face à de vraies lames

Meilleure source trouvée : [Virtual Microscope](https://virtualmicroscope.org/collections) (Open University), plus de cent lames entières, en lumière naturelle et entre polariseurs croisés, avec une échelle en millimètres. À la souris ou au clavier (Tab jusqu'à « XPL », puis Espace). Images sous licence non commerciale : regardées, jamais copiées. Comparer **à l'échelle de la lame entière** (25 à 40 µm par pixel) : les défauts de texture se voient là, pas de près.

- **Granite** ([lame S339 16](https://virtualmicroscope.org/node/383)). Couleurs et gris : bons. Nos biotites étaient des bâtonnets réguliers semés partout ; les vraies sont trapues, déchirées, groupées, logées entre les feldspaths. Nos grains avaient tous la même taille ; les vrais feldspaths sont bien plus grands que le quartz. **Corrigé** dans `sound_granite`, `granodiorite`, `diorite`, `syenite` : la biotite vient après les feldspaths dans la recette et prend la place qui reste ; magnétite moins en grappes. Reste : contours encore un peu anguleux.
- **Calcaire à oolites** ([Weldon](https://virtualmicroscope.org/node/72)). Les vraies oolites sont brunes à presque noires en lumière naturelle, inégales, avec des coquilles autour ; les nôtres étaient rose pâle et toutes rondes. **Corrigé** : brunes, plus ou moins foncées, un peu ovales. Reste : pas de coquilles ni de grains composés.
- **Calcaire à fossiles** ([Alwalton](https://virtualmicroscope.org/node/424)). Boue trop pâle, **corrigé** : gris-brun. **Reste faible** : les vraies coquilles sont feuilletées, cassées, de vingt sortes ; les nôtres sont des dessins simples et réguliers. C'est la roche la moins convaincante. **Repris le 1er janvier 2027** d'après une deuxième lame ([bioclastique](https://virtualmicroscope.org/node/1004), lumière naturelle) : surtout des débris cassés et serrés, disques et plaques d'échinodermes faits d'un seul cristal trouble, pelotes de boue, quelques nummulites et coquilles entières. Reste : pas de canal au centre des disques de crinoïdes, pas de coquilles feuilletées, et la vraie lame est plus sombre et plus serrée.
- **Micaschiste** ([Connemara](https://virtualmicroscope.org/node/83)). Nos plis se répétaient comme une tôle ondulée. **Corrigé** : plis inégaux. Reste : les micas ne contournent pas les grenats, et la vraie lame est plus serrée et plus sale.
- **Basalte** ([Clyde](https://virtualmicroscope.org/node/196)). Pâte de même allure, la nôtre plus claire : elle suit une autre lame, celle de `references/basalt`. Pas touché.
- **Gabbro** ([Huntly](https://virtualmicroscope.org/node/8)), **diorite** ([S339 20](https://virtualmicroscope.org/node/389)), **marbre** ([Donegal](https://virtualmicroscope.org/node/82)). Pas d'écart grossier. Le vrai marbre est bien plus sale et veiné que le nôtre.
**Règle du site à vérifier.** La règle du Virtual Microscope est fausse d'un facteur deux sur certaines lames (amphibolite de Donegal : 15 mm en lumière naturelle, 30 mm entre polariseurs croisés ; mylonite S339 09 : 55 mm). Une lame mesure 25 à 35 mm de large : s'en servir pour corriger.

Comparées le 1er janvier 2027, à l'œil, à l'échelle de la lame entière et de près. Corrigées dans les recettes seulement ; le moteur n'a pas changé. Mêmes corrections dans la galerie du studio.

- **Amphibolite** ([Donegal](https://virtualmicroscope.org/node/912), [grenat-amphibolite, Leeds 12](https://virtualmicroscope.org/node/171)). Nos hornblendes étaient des hexagones parfaits, vert clair. Les vraies sont trapues, serrées, sans faces, vert-brun foncé ; les minéraux clairs forment des lentilles, les opaques de petits amas. **Corrigé.** Reste : les grenats de la lame de Leeds sont criblés de quartz.
- **Gneiss** ([gneiss œillé](https://virtualmicroscope.org/node/341), [gneiss pélitique](https://virtualmicroscope.org/node/909)). Nos biotites étaient de longs bâtonnets, nos lits faisaient 1 mm. Les vraies sont courtes, déchirées, en traînées ; les lits font 3 à 5 mm ; de gros feldspaths et des quartz étirés tranchent sur une mosaïque fine. **Corrigé**, avec des lits de 2,8 mm pour qu'une petite vue en montre. `wrapped` sur les gros feldspaths : essayé, retiré, le calcul devenait trois fois plus lent pour peu de différence.
- **Mylonite à quartz** ([S339 09](https://virtualmicroscope.org/node/376)). Nos feldspaths étaient des billes rondes et les grains trop gros. La vraie est une pâte très fine, étirée, avec des rubans de quartz. **Corrigé.** La vraie a des traînées sombres plus continues, et pas de feldspath : les nôtres viennent d'un autre type de mylonite.
- **Syénite** ([Ben Loyal](https://virtualmicroscope.org/node/37)). Nos minéraux sombres étaient semés partout et nos feldspaths trop petits. Les vrais minéraux sombres forment de gros amas, les feldspaths font 3 à 5 mm. **Corrigé.** Reste : les fines lamelles des feldspaths (perthite) se voient bien mieux dans la vraie.
- **Granodiorite** ([Half Dome](https://virtualmicroscope.org/node/1936), [Loch Doon](https://virtualmicroscope.org/node/388)). Mêmes défauts, et plagioclases en lattes à coins vifs. **Corrigé** : plagioclases trapus, biotites et hornblendes plus grosses et groupées. Reste : le cœur gris et altéré des vrais plagioclases n'est pas dessiné à part.
- **Trachyte** ([Sainte-Hélène](https://virtualmicroscope.org/node/359)). Notre pâte était presque blanche. La vraie est sombre : petits pyroxènes bruns et oxydes entre les lattes. **Corrigé**, coins des feldspaths usés.
- **Andésite** ([lame I11](https://virtualmicroscope.org/node/811)). Notre pâte était trop claire et trop grosse. La vraie est brun noir, illisible à faible grossissement, avec de gros cristaux soudés entre eux. **Corrigé.** La vraie est encore plus sombre, et ses gros cristaux sont surtout des pyroxènes.
- **Rhyolite** ([rhyolite à bandes, Leicester](https://virtualmicroscope.org/node/1268)). Notre pâte était aussi claire que les cristaux. **Corrigé** : pâte brune en bandes de coulée. **Repris le 2 janvier 2027** : bandes pliées et coupées en lentilles, moins droites. Reste : elles sont encore plus régulières que les vraies. Comparée en lumière naturelle seulement.
- **Arkose** ([Leeds 07](https://virtualmicroscope.org/node/166)). Trop d'argile, feldspaths trop clairs. Dans la vraie, le contraste entre feldspath brun et quartz clair est ce qu'on voit d'abord, et les grains se touchent. **Corrigé** en partie, puis **repris le 2 janvier 2027** : feldspaths bruns sur presque toute leur surface, face au quartz clair, et sans le vert d'avant. Comparée en lumière naturelle seulement.
- **Grès à quartz** ([Penrith, Leeds 08](https://virtualmicroscope.org/node/167)). Les contours des grains ne se voyaient pas. Les vrais ont un film brun. **Corrigé** le long des pores ; reste : entre deux grains soudés, le film manque encore. Comparé en lumière naturelle seulement. Le `sandstone` livré avec Raylith n'a pas changé.
- **Siltite** ([forage IODP 210-1276A](https://www.iodp.tamu.edu/publications/210_IR/chap_03/c3_f85.htm), lumière naturelle, échelle donnée). La nôtre était toute unie. **Corrigé** : lits riches en argile et lits riches en silt, taches sombres. **Repris le 2 janvier 2027** : lits inégaux, argile en mèches. Jugé à l'œil. Une seule photo trouvée.
- **Quartzite** ([quartzite à grenat](https://virtualmicroscope.org/node/975)). Nos grains avaient tous la même taille. Les vrais vont de 0,1 à 3 mm, étirés, à contacts très sinueux. **Corrigé.**
- **Dunite** ([Norvège](https://virtualmicroscope.org/node/976)). Dans cette lame comme dans celle de `references/dunite`, les cassures forment un filet serré de petites mailles ; les nôtres étaient de longs traits droits. **Corrigé le 2 janvier 2027**, dans la recette seulement : `damage.cracks` à la place de `damage.breaks`, mailles de 95 à 420 µm. Reste : la vraie est plus sombre et plus brune le long des cassures. Comparée en lumière naturelle seulement.

## Constats sur les textures de roche

- **Contacts noirs larges du granite.** Voulus : la roche `granite` copie une vraie lame dont les grains se sont écartés, et la photo de `references/granite` montre les mêmes vides noirs. Ce n'est pas un granite ordinaire : `sound_granite` l'est.
- **Grains trop anguleux.** En partie corrigé le 31 décembre dans quatre roches (voir plus haut). Confirmé à l'œil : dans la même photo, les grains sont arrondis et à bords irréguliers ; les nôtres ont des angles vifs et de longs côtés droits. Reste à corriger.
- **Taches des feldspaths.** Corrigées le 31 décembre : voir `orthoclase`.

## Ce que le studio devra suivre

Quand les corrections seront faites :

- les vignettes de la galerie sont calculées par le studio, rien à refaire ; refaire `banner.jpg` si le granite, le calcaire ou une roche à chlorite, épidote ou disthène change ;
- image de travail : le bruit de la boue du calcaire a disparu avec la correction de `calcite` ;
- fait le 1er janvier 2027 : fiches des petits cristaux (`phases.inclusions`), des lits (`foliation.layers`, `placement.layering`) et des fossiles (`inside.aggregate_um`, `fibres`, `growth_um`, `chambers`) ; certaines n'apparaissent que si la précédente est réglée (`needs` dans `keys.json`). Sans fiche : `inside.core`, `shape.stretch`, `placement.loose`, `mosaic.matrix` ;
- fait le 2 janvier 2027 : fiche `phases.color` (variété au choix, liste propre à chaque minéral, et intensité de la teinte) ; regardée à l’écran le 2 janvier, elle ne propose que les variétés du minéral choisi ;
- **images d'avant ces corrections :** presque toutes celles du README, de `docs/images/` et du site montrent les anciennes teintes. À refaire seulement quand TONY le dira ;
- si une autre clé apparaît, lui écrire sa fiche dans `keys.json`, en français et en anglais.

## Pistes sans résultat, à ne pas refaire

- **Faces du quartz pour tous les grains** : essayé, puis limité à `habit: crystal`. Un granite se remplissait d'hexagones, ce qui est faux.
- **Moyenner plusieurs tirages par rayon** (boue du calcaire) : inutile, la moyenne sur les angles a une formule exacte, bien plus rapide.
- **MINTS**, images : aucune pour la chlorite, la biotite et la hornblende. Les valeurs y sont.
- **Alex Strekeisen** : le texte se lit, mais le navigateur n'a pas pu ouvrir les pages d'images (délai dépassé). À réessayer un autre jour.
- **Wikimedia Commons** : recherche d'images saturée ce jour-là.
- **Hugging Face, Zenodo** : photos pas encore consultées.
- **Angles du plagioclase** : inutile de rechercher le livre de Burri, Parker et Wenk ; leur table est dans la thèse de Wolfe (voir `plagioclase`). L'article de 1961 (Tobi) et celui de 1980 (Glazner) n'ont que des figures.
- **Smith College**, photos : petites et peu nombreuses ; bonnes pour les valeurs.
