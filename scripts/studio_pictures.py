"""Pictures of the studio in a real browser, at the sizes of a laptop and a desktop, in French and English.

    python scripts/studio_pictures.py OUT_FOLDER

Needs Playwright (`pip install playwright`) and Chrome or Chromium. Writes PNG files and `console.txt`, the errors of the page;
exits with 1 if there is any.
"""
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright

from raylith.studio.server import address, start

SIZES = {"1366": (1366, 768), "1920": (1920, 1080)}


def main(out: Path) -> int:
    out.mkdir(parents=True, exist_ok=True)
    server, studio = start(Path(tempfile.mkdtemp()))
    link = address(server, studio)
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
                page.click("#m-choose")
                page.wait_for_timeout(5000)
                page.screenshot(path=out / f"{lang}_{size}_2_galerie.png")
                page.click("#cards .card")
                page.wait_for_timeout(9000)
                page.screenshot(path=out / f"{lang}_{size}_3_roche_simple.png")
                page.click("#phases .item:nth-child(7)")
                page.click("#level button[data-level=complete]")
                page.mouse.move(width // 2 - 150, height // 2)
                page.wait_for_timeout(800)
                page.screenshot(path=out / f"{lang}_{size}_4_roche_complet.png")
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
                page.close()
        browser.close()
    server.shutdown()
    (out / "console.txt").write_text("\n".join(errors) + "\n", encoding="utf-8")
    print("\n".join(errors) or "no error")
    return 1 if any("error" in e or "page:" in e for e in errors) else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1])))
