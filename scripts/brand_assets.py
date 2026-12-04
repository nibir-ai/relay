"""Build Relay's original vector identity from one geometry source."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "apps/web/public/brand"
OUT.mkdir(parents=True, exist_ok=True)

# Two plug housings follow the upper stroke and diagonal leg of an R.
TOP = "M5 5h20a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z"
LEG = "M14 24l3-4a1.8 1.8 0 0 1 2.5-.3l13.7 10.5a1.8 1.8 0 0 1 .3 2.5l-3.3 4.3a1.8 1.8 0 0 1-2.5.3L14.4 27a2 2 0 0 1-.4-3z"
CABLE = "M28 9.5c9 0 10 8-2 9.9l-7 1.1c-5.8.9-7.8 2.5-5.2 4.5"
# Original squared lowercase lettering, with a descending y.
WORD = (
    "M2 10H8V14L12 10H21V16H14L8 22V34H2Z "
    "M31 10H45L51 16V25H34V28H49V34H31L28 31V16Z M34 16H43L45 18V20H34Z "
    "M58 2H64V28H70V34H62L58 30Z "
    "M84 10H97L103 16V34H97V31L94 34H83L79 30V24L84 20H97V17L94 16H82V10Z M86 25H97V28H86Z "
    "M112 10H119V26H127V10H134V38L128 44H113V38H125L127 36V32H118L112 26Z"
)


def svg(viewbox, content, label):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{viewbox}" role="img" aria-labelledby="title"><title id="title">{label}</title>{content}</svg>\n'


def mark(fill):
    return (
        f'<path d="{CABLE}" fill="none" stroke="{fill}" stroke-width="2.2" stroke-linecap="round"/>'
        f'<path d="{TOP} {LEG} M27.5 7h2.8v5h-2.8z M12.3 23.6l1.4-1.8 1.9 1.5-1.4 1.8z" fill="{fill}"/>'
    )


def word(fill):
    return f'<path d="{WORD}" fill="{fill}" fill-rule="evenodd"/>'


def lockup(symbol, lettering):
    return f'<g transform="translate(0 4)">{mark(symbol)}</g><g transform="translate(60 0)">{word(lettering)}</g>'


assets = {
    "relay-symbol.svg": '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40" role="img" aria-label="Relay symbol">' + mark("#fff") + "</svg>\n",
    "relay-wordmark.svg": svg("0 0 136 48", word("#fff"), "Relay wordmark"),
    "relay-logo.svg": svg("0 0 196 48", lockup("#67b0e8", "#dadada"), "Relay"),
    "relay-logo-light.svg": svg("0 0 196 48", lockup("#245f9a", "#232c38"), "Relay"),
    "relay-logo-black.svg": svg("0 0 196 48", lockup("#10191d", "#10191d"), "Relay"),
    "relay-logo-white.svg": svg("0 0 196 48", lockup("#fff", "#fff"), "Relay"),
    "relay-icon.svg": svg("0 0 40 40", '<rect width="40" height="40" rx="9" fill="#294ce4"/><g transform="translate(3 3) scale(.85)">' + mark("#fff") + "</g>", "Relay"),
}
for name, content in assets.items():
    (OUT / name).write_text(content, encoding="utf-8")
(ROOT / "apps/web/public/relay-mark.svg").write_text(assets["relay-icon.svg"], encoding="utf-8")
print(f"Built {len(assets)} vector brand assets and favicon.")
