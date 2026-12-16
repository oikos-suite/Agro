#!/usr/bin/env python3
"""Renders the two promo images in the README, in the suite's README style: devices standing
upright on a light ground with a fine dot grid. The screens bring the colour; the ground stays
plain. Run from the repository root:

    python3 scripts/promo/render.py

Needs Pillow. Every screen is a real capture: Agro's dashboard from docs/assets/shots, Wanda's
screens from docs/assets/shots/wanda (the site's set, light and dark) and the older social captures
in docs/assets/shots.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

W, H = 1600, 1000
SHOTS = Path("docs/assets/shots")
OUT = Path("docs/assets/mockups")
BODY, HAIRLINE = (24, 26, 28, 255), (255, 255, 255, 200)


def ground():
    """A soft top-to-bottom light, and a dot every 24 px, barely darker than the ground."""
    canvas = Image.new("RGB", (W, H), (252, 252, 253))
    canvas.paste((245, 245, 247), mask=Image.linear_gradient("L").resize((W, H)))
    draw = ImageDraw.Draw(canvas)
    for y in range(0, H, 24):
        for x in range(0, W, 24):
            r, g, b = canvas.getpixel((x, y))
            draw.rectangle((x, y, x + 1, y + 1), fill=(r - 10, g - 10, b - 10))
    return canvas.convert("RGBA")


def rounded(image, radius):
    mask = Image.new("L", image.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, image.width - 1, image.height - 1), radius, fill=255)
    image = image.convert("RGBA")
    image.putalpha(mask)
    return image


def phone(shot, height):
    """The screenshot in a thin dark body with a light hairline, as a phone seen from the front."""
    screen = Image.open(SHOTS / shot).convert("RGB")
    screen = screen.resize((round(height * screen.width / screen.height), height), Image.LANCZOS)
    bezel, radius = 10, int(height * 0.055)
    body = Image.new("RGBA", (screen.width + 2 * bezel, height + 2 * bezel), (0, 0, 0, 0))
    draw = ImageDraw.Draw(body)
    draw.rounded_rectangle((0, 0, body.width - 1, body.height - 1), radius + bezel, fill=BODY)
    draw.rounded_rectangle((1, 1, body.width - 2, body.height - 2), radius + bezel - 1, outline=HAIRLINE, width=2)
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
    draw.rounded_rectangle((0, 0, width - 1, frame.height - 1), radius, outline=(0, 0, 0, 30), width=1)
    return frame


def place(canvas, body, x, y):
    """Sets a device down at (x, y) with a soft shadow under it, blurred at quarter size."""
    pad = 84
    alpha = body.getchannel("A").point(lambda v: int(v * 0.18))
    spread = Image.new("L", (body.width + 2 * pad, body.height + 2 * pad), 0)
    spread.paste(alpha, (pad, pad))
    spread = spread.resize((spread.width // 4, spread.height // 4)).filter(ImageFilter.GaussianBlur(7))
    spread = spread.resize((body.width + 2 * pad, body.height + 2 * pad))
    dark = Image.new("RGBA", spread.size, (0, 0, 0, 255))
    dark.putalpha(spread)
    canvas.alpha_composite(dark, (x - pad, y - pad + 30))
    canvas.alpha_composite(body, (x, y))


def save(canvas, name):
    canvas.convert("RGB").save(OUT / name, quality=90, progressive=True)
    print(OUT / name)


def render():
    # Agro: one account behind every device, its dashboard counting plays from all of them.
    c = ground()
    place(c, window("agro-dashboard.webp", 1120), 240, 70)
    place(c, phone("wanda/light/home-playing.webp", 640), 110, 300)
    place(c, phone("wanda/dark/player.webp", 640), 1186, 260)
    save(c, "promo-agro-devices.jpg")
    # Agro: friends, jam rooms and playlists edited together; the phones side by side, middle raised.
    c = ground()
    bodies = [phone(f"wanda-{name}.jpg", 820) for name in ("friends", "jam", "playlist-share")]
    gap = 70
    x = (W - sum(b.width for b in bodies) - 2 * gap) // 2
    for body, top in zip(bodies, (150, 90, 150)):
        place(c, body, x, top)
        x += body.width + gap
    save(c, "promo-agro-social.jpg")


if __name__ == "__main__":
    render()
