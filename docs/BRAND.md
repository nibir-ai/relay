# Relay identity

Relay is a local API tester. Its mark combines two plug housings and a connecting cable in the silhouette of an R. It belongs beside the work: compact in the header, recognizable in a browser tab, and legible in one color. The browser title is `Relay - <application title>`, taken from the host application. The standalone tester adopts the discovered OpenAPI title.

## Master assets

Original geometry lives in [brand_assets.py](../scripts/brand_assets.py). Run `python scripts/brand_assets.py` to rebuild all SVG masters and the favicon. The lettering is outlined; logos require no installed font.

- [Primary logo](../apps/web/public/brand/relay-logo.svg): iris mark, off-white wordmark, transparent background.
- [Light logo](../apps/web/public/brand/relay-logo-light.svg): violet mark and plum-black lettering.
- [Black](../apps/web/public/brand/relay-logo-black.svg) and [white](../apps/web/public/brand/relay-logo-white.svg): monochrome applications.
- [Symbol](../apps/web/public/brand/relay-symbol.svg) and [wordmark](../apps/web/public/brand/relay-wordmark.svg): independent white alpha masters for theme-aware application.
- [Icon](../apps/web/public/brand/relay-icon.svg): a violet tile with the white plug mark.
- [Identity sheet](../apps/web/public/brand/identity.html): preview and SVG downloads, served at `/relay/brand/identity.html` in a native backend.

## Use

Keep the horizontal logo's proportions. Leave clear space of at least one upright's width around its visible silhouette. Use the symbol at 16px or larger; use the complete lockup at 128px or larger. At small sizes, use the mark alone. Avoid adding glow, gradients, outlines, animation or extra enclosing tiles to the header logo.

New workspaces open in Midnight Glass, with a dark plum rail, translucent panels and pale iris accents. Saved theme preferences take precedence. The light workspace uses a lavender navigation rail, an ink-colored primary action and a white reading surface. Endpoint cards pair color with a written HTTP method. Lavender marks GET, mint POST, apricot PUT, lilac PATCH and rose DELETE. The desktop collection board uses the same method colors. Saved dark themes retain their own contrast palette.

Use system sans for controls and headings, and monospace for paths, payloads and timing. The rounded, lowercase wordmark is drawn independently of either font. Keep the mark stationary. Motion belongs to opening an endpoint, a request in flight and the arrival of its response.
