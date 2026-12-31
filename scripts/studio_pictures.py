"""Pictures of the studio in a real browser, at the sizes of a laptop and a desktop, in French and English.

    python scripts/studio_pictures.py OUT_FOLDER [ADDRESS FOLDER]

With ADDRESS, the one that `raylith studio` printed, and the FOLDER of that studio, it looks at a studio started apart, as a
person does, and also saves a rock from the page and checks the files written.

Needs Playwright (`pip install playwright`) and Chrome or Chromium. Writes PNG files and `console.txt`, the errors of the page;
exits with 1 if there is any.
"""
import re
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright

SIZES = {"1366": (1366, 768), "1920": (1920, 1080)}
#: Looks at the page without a picture: what passes the window, text cut short, controls thicker than the chart allows.
LAYOUT = """() => {
  const out = [];
  const seen = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== 'hidden'; };
  const name = (e) => (e.id ? '#' + e.id : e.tagName.toLowerCase() + (e.className && typeof e.className === 'string' ? '.' + e.className.split(' ')[0] : ''));
  if (document.documentElement.scrollWidth > innerWidth + 1) out.push('page wider than the window: ' + document.documentElement.scrollWidth);
  if (document.documentElement.scrollHeight > innerHeight + 1) out.push('page higher than the window: ' + document.documentElement.scrollHeight);
  for (const e of document.querySelectorAll('button, select, input[type=text], .num, .item, .tab, .segmented')) {
    if (!seen(e)) continue;
    const h = e.getBoundingClientRect().height;
    const big = e.closest('.welcome, .dialog, .card, .model, .recentrow') || e.matches('.model, .recentrow, .card');
    if (!big && h > 26.5) out.push('thick control ' + name(e) + ' ' + Math.round(h) + ' px: ' + (e.textContent || '').trim().slice(0, 40));
  }
  for (const e of document.querySelectorAll('label, button, .nm, .tab, figcaption, h2, b, .caption, .share, .val, span, small, option')) {
    if (!seen(e) || e.children.length > 1) continue;
    const text = (e.textContent || '').trim();
    if (!text) continue;
    if (e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflow !== 'visible') out.push('text cut ' + name(e) + ': ' + text.slice(0, 60));
    const box = e.getBoundingClientRect();
    let scrolled = false;
    for (let up = e.parentElement; up; up = up.parentElement) { if (/auto|scroll/.test(getComputedStyle(up).overflowY)) { scrolled = true; break; } }
    if (!scrolled && (box.right > innerWidth + 1 || box.bottom > innerHeight + 1)) out.push('outside the window ' + name(e) + ': ' + text.slice(0, 60));
  }
  return [...new Set(out)];
}"""


def look(page, where: str) -> None:
    for line in page.evaluate(LAYOUT):
        print(f"LAYOUT {where}: {line}", flush=True)


def for_readme(browser, link: str, out: Path) -> None:
    """The Rock screen in English, as in README.md."""
    page = browser.new_page(viewport={"width": 1600, "height": 900})
    page.add_init_script("for (const [k, v] of [['lang', 'en'], ['theme', 'light'], ['tour', 'seen']]) localStorage.setItem('raylith.' + k, v)")
    page.goto(link)
    page.click("#m-choose")
    page.click("#cards .card:has-text('Gabbro')")
    page.wait_for_timeout(1500)
    page.click("#phases .item:has-text('plagioclase')")
    page.wait_for_timeout(15000)                                    # the fine image, not the first draft
    page.screenshot(path=out / "readme.png")
    page.close()


def main(out: Path, link: str | None = None, folder: Path | None = None) -> int:
    out.mkdir(parents=True, exist_ok=True)
    server = None
    if link is None:
        from raylith.studio.server import address, start

        server, studio = start(Path(tempfile.mkdtemp()))
        link, folder = address(server, studio), studio.folder
    errors: list[str] = []
    with sync_playwright() as p:
        try:
            browser = p.chromium.launch(channel="chrome")
        except Exception:
            browser = p.chromium.launch()
        for lang in ("fr", "en"):
            for size, (width, height) in SIZES.items():
                page = browser.new_page(viewport={"width": width, "height": height})
                page.on("console", lambda m: errors.append(f"{lang} {size} {m.type}: {m.text}") if m.type in ("error", "warning") else None)
                page.on("pageerror", lambda e: errors.append(f"{lang} {size} page: {e}"))
                page.add_init_script(f"localStorage.setItem('raylith.lang', '{lang}')")
                page.goto(link)
                page.wait_for_selector("#welcome:not(.hidden)")
                page.wait_for_timeout(2500)
                page.screenshot(path=out / f"{lang}_{size}_1_accueil.png")
                look(page, f"{lang} {size} welcome")
                page.click("#m-choose")
                page.wait_for_timeout(5000)
                page.screenshot(path=out / f"{lang}_{size}_2_galerie.png")
                page.click("#cards .card")
                page.click("#tourskip")                             # the first tour comes once a rock is chosen, not before
                page.wait_for_timeout(9000)
                page.screenshot(path=out / f"{lang}_{size}_3_roche_simple.png")
                look(page, f"{lang} {size} rock simple")
                page.click("#phases .item:nth-child(7)")
                page.click("#level button[data-level=complete]")
                page.mouse.move(width // 2 - 150, height // 2)
                page.wait_for_timeout(800)
                page.screenshot(path=out / f"{lang}_{size}_4_roche_complet.png")
                look(page, f"{lang} {size} rock complete")
                frame = page.locator(".frame").first.bounding_box()
                page.mouse.move(frame["x"] + 100, frame["y"] + 100)
                page.mouse.down()
                page.mouse.move(frame["x"] + 160, frame["y"] + 100, steps=6)
                page.mouse.up()
                page.locator("#props .prop label").first.hover()
                page.wait_for_timeout(1200)
                page.screenshot(path=out / f"{lang}_{size}_5_platine_aide.png")
                page.click("#rockparts .item:nth-child(2)")
                page.wait_for_timeout(300)
                page.screenshot(path=out / f"{lang}_{size}_6_remplissage.png")
                look(page, f"{lang} {size} filling")
                if lang == "fr" and size == "1366":
                    page.click("#save")
                    page.fill("#savename", "essai_windows")
                    page.click("#saveok")
                    for _ in range(90):                             # the images are computed again at full quality
                        if folder and (folder / "essai_windows_lpa.png").exists():
                            break
                        page.wait_for_timeout(1000)
                    page.wait_for_timeout(1000)
                    page.screenshot(path=out / f"{lang}_{size}_6b_enregistre.png")
                    written = sorted(p.name for p in folder.iterdir()) if folder else []
                    print(f"SAVED {written}", flush=True)
                    if "essai_windows.yml" not in written or "essai_windows_lpa.png" not in written:
                        errors.append("fr 1366 save: files not written")
                page.click("#studios button[data-studio=series]")
                page.wait_for_timeout(1500)
                page.screenshot(path=out / f"{lang}_{size}_7_serie.png")
                look(page, f"{lang} {size} series")
                if folder and lang == "fr" and size == "1366":         # a whole series, as a person starts it
                    page.evaluate("""() => { S.run.rocks = new Set(['granite', 'gabbro', 'basalt', 'gneiss', 'sandstone', 'limestone']);
                        S.run['cut.width'] = 480; S.run['cut.height'] = 320; S.run['cut.pixel_um'] = 6; S.run['views.xpl'] = '0,45';
                        S.run.name = 'serie_windows'; drawSeriesLeft(); drawSeriesProps(); seriesChanged(); }""")
                    page.wait_for_timeout(800)
                    page.click("#run")
                    for _ in range(600):                            # the page forbids code built from text: ask it in turn
                        if re.search("finie|done", page.text_content("#seriesmessage") or ""):
                            break
                        page.wait_for_timeout(1000)
                    page.click("#sheet")
                    page.wait_for_timeout(3000)
                    page.screenshot(path=out / f"{lang}_{size}_8_serie_finie.png")
                    made = sorted(p.name for p in (folder / "serie_windows").iterdir())
                    images = len(list((folder / "serie_windows" / "images").iterdir()))
                    print(f"SERIES {made} images={images}", flush=True)
                    if "planche.jpg" not in made or images != 6 * 3:
                        errors.append("fr 1366 series: files not written")
                page.close()
        for_readme(browser, link, out)
        browser.close()
    if server:
        server.shutdown()
    (out / "console.txt").write_text("\n".join(errors) + "\n", encoding="utf-8")
    print("\n".join(errors) or "no error")
    return 1 if any("error" in e or "page:" in e or "save:" in e or "series:" in e for e in errors) else 0


if __name__ == "__main__":
    given = sys.argv[1:]
    sys.exit(main(Path(given[0]), given[1] if len(given) > 1 else None, Path(given[2]) if len(given) > 2 else None))
