# Les pores

L’eau et le pétrole passent par les vides d’une roche. Raylith trouve ces vides, les mesure, et dit s’ils se rejoignent.

```{picture} pores
Un grès en lumière naturelle. Les pores sont peints en bleu, comme avec la résine des laboratoires.
```

## À vous d’essayer

Si Raylith n’est pas encore installé :

```sh
pip install raylith
```

Lancez cet exemple.

```{run}
import raylith

section = raylith.Rock("sandstone").cut(1000, 750, pixel_um=4, seed=2)
result = raylith.measure.pores(section, depth_um=1500)

print(f"pores dans l'image :               {result['share']:.1%}")
print(f"plus grand groupe, sur la lame :   {result['largest']:.0%}")
print(f"plus grand groupe, dans la roche : {result['volume']['largest']:.0%}")
```

## Comment le lire

Les pores occupent {value}`result['share'] :.1%` de l’image. Sur la lame, ils ont l’air séparés : le plus grand groupe n’en réunit que {value}`result['largest'] :.0%`.

Dans la roche, ils se rejoignent aussi au-dessus et au-dessous de la lame. Là, le plus grand groupe en réunit {value}`result['volume']['largest'] :.0%`. Une lame seule ne peut pas le montrer.

## Les limites

> Raylith dit si les vides se rejoignent. Il ne calcule pas à quelle vitesse l’eau y passe.
