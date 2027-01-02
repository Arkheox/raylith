# Changes

## 0.0.2

Rocks and minerals closer to real thin sections. The same recipe and the same seed give another image than with 0.0.1: keep the version
with your images.

**Minerals**, set beside real sections and atlases (what was seen, and what is still missing, is in
[docs/registre-mineraux.md](docs/registre-mineraux.md), in French):

- Calcite: pale grey, with crossed sets of twins; its bright colours are softened by the cone of light of the condenser (`light.cone`).
- Biotite, hornblende, chlorite, penninite, serpentines, iddingsite, sphalerite: truer tints.
- Garnet, augite, hornblende, olivine, kyanite, sillimanite, staurolite, tourmaline, muscovite: breaks and cleavages as visible as in real sections.
- `phases.color`: another usual colour of a mineral (`variety`), and how deep it is (`depth`). Biotite `red` or `green`, hornblende `brown`,
  chlorite `brown`, augite `brown` or `green`, garnet `pale`, lizardite and antigorite `yellow`, sphalerite `pale` or `dark`.
- `phases.inclusions`: small crystals held inside the grains. None without the key.

**Rocks**

- Gneiss, amphibolite, mylonite, quartzite, syenite, granodiorite, trachyte, andesite, rhyolite, arkose, sandstone, siltstone, dunite and
  limestone redone. The cement and the fossils of the limestone no longer show false colours between crossed polars.

**Studio**: sheets for the colours, the small crystals held inside, the layers and the fossils.

**Documentation**: a site in English and French, [raylith.arkheox.com](https://raylith.arkheox.com), with every key, every setting and every
function.

**Fixed**: the limits of memory are told before they are reached; clearer messages.

**Known limits**: no petrographer has validated the images. The veins of albite in potassic feldspars are too thin and too straight. Most
rocks were compared with a single real section. Zircon, penninite and sphalerite were compared with fewer than three.

## 0.0.1

First version.
