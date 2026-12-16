#!/usr/bin/env python3
"""Renders the promo image in the README, in the suite's README style: devices standing upright on
the product's colour, with grain, arcs, the name as a ribbon and Oikos shapes (banner.py). Run from
the repository root:

    python3 scripts/promo/render.py

Needs Pillow. Every screen is a real capture: Agro's dashboard from docs/assets/shots and Wanda's
screens from docs/assets/shots/wanda (the site's set, light and dark).
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

import banner

SHOTS = Path("docs/assets/shots")
OUT = Path("docs/assets/mockups")


def rounded(image, radius):
    mask = Image.new("L", image.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, image.width - 1, image.height - 1), radius, fill=255)
    image = image.convert("RGBA")
    image.putalpha(mask)
    return image


def phone(shot, height):
    """The screenshot in a thin dark body with a faint light hairline, as a phone seen from the front."""
    screen = Image.open(SHOTS / shot).convert("RGB")
    screen = screen.resize((round(height * screen.width / screen.height), height), Image.LANCZOS)
    bezel, radius = 10, int(height * 0.055)
    body = Image.new("RGBA", (screen.width + 2 * bezel, height + 2 * bezel), (0, 0, 0, 0))
    draw = ImageDraw.Draw(body)
    draw.rounded_rectangle((0, 0, body.width - 1, body.height - 1), radius + bezel, fill=(18, 18, 22, 255))
    draw.rounded_rectangle((1, 1, body.width - 2, body.height - 2), radius + bezel - 1,
                           outline=(255, 255, 255, 90), width=2)
    body.alpha_composite(rounded(screen, radius), (bezel, bezel))
    return body


def window(shot, width):
    """A browser window around the screenshot: a light title bar with three dots and an address pill."""
    page = Image.open(SHOTS / shot).convert("RGB")
    page = page.resize((width, round(width * page.height / page.width)), Image.LANCZOS)
    bar, radius = 44, 22
    frame = Image.new("RGBA", (width, page.height + bar), (243, 242, 247, 255))
    frame.paste(page, (0, bar))
    frame = rounded(frame, radius)
    draw = ImageDraw.Draw(frame)
    for i in range(3):
        draw.ellipse((22 + i * 22, 16, 34 + i * 22, 28), fill=(205, 202, 214))
    draw.rounded_rectangle((width // 2 - 150, 10, width // 2 + 150, 34), 12, fill=(255, 255, 255))
    return frame


def place(canvas, body, x, y):
    """Sets a device down at (x, y) with a deep, soft shadow under it, blurred at quarter size."""
    pad = 84
    alpha = body.getchannel("A").point(lambda v: int(v * 0.4))
    spread = Image.new("L", (body.width + 2 * pad, body.height + 2 * pad), 0)
    spread.paste(alpha, (pad, pad))
    spread = spread.resize((spread.width // 4, spread.height // 4)).filter(ImageFilter.GaussianBlur(9))
    spread = spread.resize((body.width + 2 * pad, body.height + 2 * pad))
    dark = Image.new("RGBA", spread.size, (8, 4, 24, 255))
    dark.putalpha(spread)
    canvas.alpha_composite(dark, (x - pad, y - pad + 26))
    canvas.alpha_composite(body, (x, y))


def devices():
    # Agro: one account behind every device, its dashboard counting plays from all of them.
    tone = banner.AGRO
    c = banner.ground(tone)
    banner.arcs(c, tone)
    banner.ribbon(c, tone, "Agro")
    banner.shape(c, tone, -70, 610, 300, lobes=9, depth=0.08, turn=0.2)
    banner.shape(c, tone, 1380, 30, 220, lobes=6, depth=0.12, turn=0.5)
    c = banner.grain(c)
    place(c, window("agro-dashboard.webp", 1100), 250, 96)
    place(c, phone("wanda/light/home-playing.webp", 640), 110, 300)
    place(c, phone("wanda/dark/player.webp", 640), 1186, 262)
    # Glass only where there is nothing to read: the window's title-bar corner, the ground below it.
    banner.glass(c, tone, 186, 26, 132, lobes=9, depth=0.08, turn=0.3)
    banner.glass(c, tone, 640, 846, 176, lobes=12, depth=0.06, turn=0.1)
    save(c, "promo-agro-devices.jpg")


def social():
    # Agro: friends listening now, a jam everyone hears at once, a playlist friends can edit.
    tone = banner.AGRO
    c = banner.ground(tone)
    banner.arcs(c, tone)
    banner.ribbon(c, tone, "Agro")
    banner.shape(c, tone, 150, -90, 290, lobes=12, depth=0.06, turn=0.4)
    banner.shape(c, tone, 1250, 680, 350, lobes=9, depth=0.08, turn=0.1)
    c = banner.grain(c)
    bodies = [phone(f"wanda/{shot}.webp", 780) for shot in ("light/friends", "dark/jam", "light/collab-sheet")]
    gap = 70
    x = (banner.W - sum(b.width for b in bodies) - 2 * gap) // 2
    for body, top in zip(bodies, (170, 110, 170)):
        place(c, body, x, top)
        x += body.width + gap
    # Glass on the ground at either side, clear of the phones.
    banner.glass(c, tone, 12, 560, 150, lobes=6, depth=0.12, turn=0.2)
    banner.glass(c, tone, 1440, 140, 146, lobes=9, depth=0.08, turn=0.6)
    save(c, "promo-agro-social.jpg")


def save(canvas, name):
    canvas.convert("RGB").save(OUT / name, quality=90, progressive=True)
    print(OUT / name)


if __name__ == "__main__":
    devices()
    social()
