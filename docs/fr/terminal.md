# Le terminal

Toutes les commandes de Raylith, à taper dans un terminal. Tout ce qu’elles font peut aussi se faire [en Python](python/index), et presque tout [à la souris](guides/studio). Les messages de Raylith dans le terminal sont en anglais.

## `raylith render`

Fait quelques images d’une roche : une que Raylith connaît, ou votre propre fichier.

```{terminal}
:made: Fichiers créés
raylith render granite --mode ppl xpl --stage-deg 0 45 --width 300 --height 200 --pixel-um 10 --out images
```

```{images}
images/granite_ppl_0.png = lumière naturelle
images/granite_xpl_0.png = lumière polarisée
images/granite_xpl_45.png = lumière polarisée, platine à 45°
```

```{command} render
# La lame
--out OUT: Dossier des images.
--width WIDTH: Largeur, en pixels.
--height HEIGHT: Hauteur, en pixels.
--pixel-um PIXEL_UM: Taille d’un pixel, en micromètres.
--thickness-um THICKNESS_UM: Épaisseur de la lame, 30 en règle générale.
--supersample SUPERSAMPLE: Rayons le long de chaque côté d’un pixel : plus il y en a, plus les bords sont doux, et plus c’est long.
--direction WAY: Coupe une autre face de la roche : `front`, `side`, ou deux angles comme `60,90` : de combien la lame penche, et vers où.
--three: Coupe trois lames à angle droit dans un même bloc : `top`, `front` et `side`.
--seed SEED: Le même numéro donne la même roche.
--vary VARY: Un autre échantillon de la même roche : 0.2 s’en écarte de 20 %.
--set NAME=VALUE: Change la recette, comme `settings.light.lamp=halogen`. On peut la répéter.
# Le microscope
--mode MODE: `ppl`, `xpl` ou `rl`, un ou plusieurs.
--stage-deg ANGLE: Angles de la platine, un ou plusieurs.
--plate-nm NM: Lame auxiliaire : 530 pour la lame rouge ; deux valeurs pour un coin, de gauche à droite.
--analyzer-offset-deg ANGLE: Polariseurs pas tout à fait croisés, de cet angle.
--exposure EXPOSURE: Luminosité.
--defocus-um DEFOCUS_UM: Distance de la mise au point. Elle montre les lignes de Becke.
--aperture NA: Nombre gravé sur l’objectif, comme 0.10 (4x), 0.25 (10x) ou 0.65 (40x).
--condenser NA: Ouverture de la lumière sous la lame ; par défaut, celle de l’objectif.
--ideal: Sans les défauts d’un appareil photo.
--blur-um BLUR_UM: Flou de l’objectif : 0.7 en règle générale.
--noise NOISE: Bruit de l’appareil, en part du blanc : 0.006 en règle générale.
--vignetting VIGNETTING: Lumière perdue dans les coins, en part : 0.12 en règle générale.
--bits {8,16}: Niveaux des images.
# Films et figures
--turn FORMAT: La platine qui tourne, en image animée : `gif` (par défaut), `webp`, `png`, ou `mp4`, qui demande `pip install "raylith[mp4]"`.
--turn-step-deg TURN_STEP_DEG: Angle entre deux de ses images.
--dive FORMAT: Un film qui traverse la roche, lame après lame : `webp` (par défaut), `gif`, `png` ou `mp4`.
--dive-view VIEW: Ce qu’il montre : `ppl`, `xpl`, `rl`, ou, beaucoup plus vite, `mineral` ou `scan`.
--dive-direction WAY: Vers le bas, de lame en lame (`top`), ou à travers une autre face (`front`, `side`).
--dive-length-um DIVE_LENGTH_UM: Longueur du trajet, autour du milieu : 400 en règle générale.
--dive-step-um DIVE_STEP_UM: D’une image à la suivante : 10 en règle générale.
--conoscopy COLUMN ROW: Figure d’interférence du cristal à un pixel. On peut la répéter.
--figures PICK: Figure d’interférence d’un grain de chaque minéral : `random` (en règle générale), `largest` ou `optic_axis`.
--figure-camera: Figures d’interférence avec le bruit, le flou et les poussières d’un appareil photo.
# Cartes et mesures
--maps MAP: Cartes exactes à écrire, sous forme de nombres. Elles sont toutes dans [les cartes](python/maps).
--color NAME=COLOR: Ces cartes en couleurs aussi, chacune avec sa légende ; `quartz=#3d6fb6` change une couleur.
--stats: Mesure les minéraux et chaque grain.
--measure NAME=OPTIONS: Écrit une mesure. Les noms et les options sont ceux des [mesures en Python](python/measure), comme `'point_count={points: 500}'`.
--ebsd: Orientation des cristaux dans un fichier `.ctf`, pour MTEX.
# En trois dimensions
--solid FORMAT: La roche autour de la lame : `html` (une page à regarder), `glb` (Blender), `vtp` (ParaView).
--volume FORMAT: La même en petits cubes : `npz` (Python), `tif` (Fiji), `vti` (ParaView).
--scan FORMAT: Le même bloc en gris, comme le donne un scanner à rayons X : `tif` (Fiji), `npz` (Python, avec la vérité).
--energy-kev ENERGY_KEV: Énergie de ses rayons X, de 10 à 200 : 50 en règle générale.
--volume-depth-um VOLUME_DEPTH_UM: Hauteur du bloc ; par défaut la moitié du plus petit côté de l’image.
--volume-step-um VOLUME_STEP_UM: Côté d’un cube ; par défaut 1/200 du plus grand côté de l’image.
# Ce qu’elle raconte
--quiet: Seulement les fichiers créés et les erreurs.
--verbose: Chaque étape, aussi celles d’un film ou d’une simulation.
--log FILE: Écrit aussi chaque étape dans ce fichier, avec sa date.
```

## `raylith run`

Fait toute une série à partir d’[un fichier de simulation](yaml/simulation). Relancée après un arrêt, elle reprend où elle en était.

```{command} run
--out OUT: Dossier des résultats.
--count COUNT: Nombre de lames, à la place de celui du fichier.
--quiet: Seulement les fichiers créés et les erreurs.
--verbose: Chaque étape.
--log FILE: Écrit aussi chaque étape dans ce fichier, avec sa date.
```

## `raylith check`

Lit vos fichiers sans rien calculer, et dit ce qui ne va pas, et à quelle ligne. Voici un fichier avec deux erreurs :

```{file} bad.yml
name: bad
phases:
- { mineral: quartz, fraction: 0.7, size: 300 }
- { mineral: biotite, fraction: rest }
```

```{terminal}
:prints:
raylith check bad.yml
```

Raylith a trouvé deux problèmes : la partie `mosaic` manque, et la clé `size` n’existe pas, à la ligne 3. Il propose les noms possibles : ici, c’était `size_um`.

```{command} check
--json: La réponse en JSON, pour les programmes : chaque erreur avec sa ligne, sa place et sa raison.
```

## `raylith list`

Les noms que Raylith connaît : `rocks`, les roches, `minerals`, les minéraux, ou `fabrics`, les orientations de cristaux publiées.

```{terminal}
:prints:
raylith list rocks
```

## `raylith show`

Affiche une recette, un minéral, une fabrique, ou `settings`, tous les réglages du moteur. C’est un bon départ pour votre propre roche : `raylith show granite > my_rock.yml`.

```{terminal}
:prints:
raylith show quartzite
```

## `raylith studio`

Ouvre [le studio](guides/studio) dans le navigateur. Rien ne quitte votre ordinateur.

```{command} studio
--folder FOLDER: Le seul endroit où le studio écrit.
--port PORT: Port sur cet ordinateur ; un port libre par défaut.
--no-browser: Affiche l’adresse sans ouvrir le navigateur.
```

## `raylith ebsd`

Transforme des orientations mesurées sur une vraie roche en clé `lattice` d’une recette. Elle prend le fichier `.ctf`, puis le minéral : `raylith ebsd quartzite.ctf Quartz`.

```{command} ebsd
--most MOST: Nombre d’orientations gardées.
--spread-deg SPREAD_DEG: Dispersion autour de chacune, en degrés.
```

## `raylith schema`

Affiche la description d’une sorte de fichier, `rock` ou `simulation`, en JSON Schema. Des éditeurs comme VS Code s’en servent pour compléter les clés et souligner les erreurs.

## `raylith skill`

Affiche le guide qui apprend à un agent d’IA à se servir de Raylith, ou l’installe dans le dossier de ses compétences.

```{command} skill
--to FOLDER: Dossier des compétences de l’agent.
```

## `raylith mcp`

Permet à une application d’IA d’utiliser Raylith directement, par le Model Context Protocol. C’est l’application qui lance cette commande.

```{command} mcp
--folder FOLDER: Le seul endroit où des fichiers sont lus et écrits.
--most-pixels MOST_PIXELS: Plus grande lame permise, avant le suréchantillonnage.
--seconds SECONDS: Temps le plus long passé sur une simulation par un appel.
--preview-px PREVIEW_PX: Plus grand côté des images montrées à l’agent.
```
