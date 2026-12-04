"""Build Relay's original vector identity from one geometry source."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "apps/web/public/brand"
OUT.mkdir(parents=True, exist_ok=True)

# Two plug housings follow the upper stroke and diagonal leg of an R.
TOP = "M6 3.5h14.8a3.8 3.8 0 0 1 3.8 3.8v3.4a3.8 3.8 0 0 1-3.8 3.8H6a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2Z"
LEG = "M14.5 21.7a2.8 2.8 0 0 1 3.9-.3L33 33.6a2.2 2.2 0 0 1 .2 3.1l-2.2 2.5a2.2 2.2 0 0 1-3.1.2L13.5 27.2a2.8 2.8 0 0 1-.3-3.9Z"
CABLE = "M26.4 9c9.8 0 10.1 11.3-.3 11.3H16c-6.1 0-9.8 3.5-9.8 9.2v4.8M8 25.2c1.6-2.8 4-3.3 7.1-.7"
# Drawn as single strokes with open counters so the wordmark survives small sizes.
WORD = (
    "M6 32V13m0 10c0-7 4-11 11-11 "
    "M38 27c-2 5-13 8-17 0-4-8 0-16 8-16 7 0 10 5 9 11H21 "
    "M48 3v24q0 5 5 5 "
    "M78 13v19m0-12c-1-12-22-11-20 4 2 12 20 10 20-4 "
    "M89 13l8 18m11-18L97 37q-2 5-8 5"
)


def svg(viewbox, content, label):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{viewbox}" role="img" aria-labelledby="title"><title id="title">{label}</title>{content}</svg>\n'


def mark(fill):
    return (
        f'<path d="{CABLE}" fill="none" stroke="{fill}" stroke-width="3.4" stroke-linecap="round"/>'
        f'<path d="{TOP} {LEG} M24 6.2h2.4a1 1 0 0 1 1 1v3.7a1 1 0 0 1-1 1H24z" fill="{fill}"/>'
    )


def word(fill):
    return f'<path d="{WORD}" fill="none" stroke="{fill}" stroke-width="5.4" stroke-linecap="round" stroke-linejoin="round"/>'


def lockup(symbol, lettering):
    return f'<g transform="translate(0 4)">{mark(symbol)}</g><g transform="translate(53 0)">{word(lettering)}</g>'


assets = {
    "relay-symbol.svg": '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40" role="img" aria-label="Relay symbol">' + mark("#fff") + "</svg>\n",
    "relay-wordmark.svg": svg("0 0 114 47", word("#fff"), "Relay wordmark"),
    "relay-logo.svg": svg("0 0 168 48", lockup("#bcb1ff", "#f8f7fc"), "Relay"),
    "relay-logo-light.svg": svg("0 0 168 48", lockup("#5442c8", "#262331"), "Relay"),
    "relay-logo-black.svg": svg("0 0 168 48", lockup("#262331", "#262331"), "Relay"),
    "relay-logo-white.svg": svg("0 0 168 48", lockup("#fff", "#fff"), "Relay"),
    "relay-icon.svg": svg("0 0 40 40", '<rect width="40" height="40" rx="11" fill="#5140c1"/><g transform="translate(3 3) scale(.85)">' + mark("#fff") + "</g>", "Relay"),
}
for name, content in assets.items():
    (OUT / name).write_text(content, encoding="utf-8")
(ROOT / "apps/web/public/relay-mark.svg").write_text(assets["relay-icon.svg"], encoding="utf-8")
print(f"Built {len(assets)} vector brand assets and favicon.")
