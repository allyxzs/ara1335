#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the lilac anthology UI: a shelf of book spines beside the open
anthology pages, with the real demo numbers (6 of 12 poems, themes 10/10,
eras 5/5).
"""
import os
import textwrap

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SHADES = ["#c4b5fd", "#a78bfa", "#f0abfc", "#ddd6fe", "#8b5cf6", "#e9d5ff"]
POEMS = [
    ("Salt and Cedar", "Lina Mar", 1789, 44, "sea · nature"),
    ("A Field of Bells", "Oren Vale", 1820, 12, "faith · nature · childhood"),
    ("Letters Never Sent", "Alba Norte", 1935, 24, "love · war · memory"),
    ("The Night Train North", "Vera Luz", 1957, 28, "exile · night · city"),
    ("Winter Apiary", "Tomas Rey", 1968, 14, "nature · childhood"),
    ("What the River Keeps", "Ana Foz", 2019, 22, "sea · memory · nature"),
]


def font(size, bold=False, serif=False):
    names = []
    if serif:
        names = ["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if bold
                 else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"]
    names += ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
              else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for p in names:
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def spine_label(text, height):
    f = font(16, True)
    probe = ImageDraw.Draw(Image.new("RGBA", (10, 10)))
    while text and probe.textlength(text, font=f) > height - 16:
        text = text.rsplit(" ", 1)[0] if " " in text else text[:-1]
    img = Image.new("RGBA", (max(height, 60), 34), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.text((8, 7), text, font=f, fill=(46, 16, 101, 255))
    return img.rotate(90, expand=True)


def frame(sel=3):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (21, 10, 36))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(21 + int(14 * y / H), 10 + int(6 * y / H), 36 + int(22 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=hx("#7c3aed") + (70,))
    d.ellipse([840, 430, 1380, 920], fill=hx("#c026d3") + (50,))
    # top bar
    d.rounded_rectangle([48, 34, 600, 90], 28, fill=(255, 255, 255, 20), outline=(196, 181, 253, 90))
    d.text((74, 48), "ARA 1335 · Poetry Curator", font=font(26, True), fill=(245, 240, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 34, x + 60, 90], 28,
                            fill=hx("#c4b5fd") if i == 0 else (255, 255, 255, 22))
        d.text((x + 15, 50), lab, font=font(20, True),
               fill=(46, 16, 101) if i == 0 else (237, 233, 254))
    d.text((52, 112), "The shelf · open anthology", font=font(30, True), fill=(245, 240, 255))
    # shelf panel
    d.rounded_rectangle([48, 168, 520, 560], 30, fill=(255, 255, 255, 16), outline=(196, 181, 253, 80), width=2)
    base = 512
    x = 84
    for i, (title, _author, year, lines, _themes) in enumerate(POEMS):
        h = min(300, 150 + lines * 4)
        lift = 14 if i == sel else 0
        d.rounded_rectangle([x, base - h - lift, x + 56, base - lift], 8,
                            fill=hx(SHADES[i]), outline=(240, 171, 252, 255) if i == sel else (255, 255, 255, 90),
                            width=4 if i == sel else 1)
        label = spine_label(f"{title} · {year}", h - 24)
        img.paste(label, (x + 11, base - lift - label.height - 10), label)
        x += 68
    d.rounded_rectangle([70, base, 498, base + 16], 6, fill=hx("#3b2a5e"))
    # open book
    title, author, year, lines, themes = POEMS[sel]
    d.rounded_rectangle([548, 168, 1152, 560], 22, fill=hx("#faf7ff"))
    d.rounded_rectangle([850, 168, 1152, 560], 22, fill=hx("#e9e2fb"))
    d.line([(850, 180), (850, 548)], fill=hx("#c4b5fd"), width=3)
    d.text((580, 196), f"OPEN ANTHOLOGY · {sel + 1}/6", font=font(17, True), fill=hx("#7c3aed"))
    y = 238
    for line in textwrap.wrap(title, 13):
        d.text((580, y), line, font=font(30, True, serif=True), fill=hx("#2e1065"))
        y += 38
    d.text((580, y + 6), f"by {author}", font=font(22, serif=True), fill=hx("#5b21b6"))
    d.text((580, y + 52), f"Year: {year}", font=font(20, True), fill=hx("#2e1065"))
    yy = y + 96
    for line in textwrap.wrap(themes, 24):
        d.text((580, yy), line, font=font(19, True), fill=hx("#6d28d9"))
        yy += 28
    d.text((882, 196), "CONTEXT NOTE", font=font(17, True), fill=hx("#7c3aed"))
    note = f"{year} · {lines} lines. Introduces its themes to the anthology and opens its era on the shelf."
    yy = 238
    for line in textwrap.wrap(note, 24):
        d.text((882, yy), line, font=font(21, serif=True), fill=hx("#2e1065"))
        yy += 32
    d.text((882, 440), f"{lines}", font=font(58, True), fill=hx("#6d28d9"))
    d.text((882, 508), "lines in this poem", font=font(18, True), fill=hx("#5b21b6"))
    # stats row
    cards = [("SELECTED", "6 / 12"), ("THEMES", "10 / 10"), ("ERAS", "5 / 5"), ("AVG LINES", "24.0")]
    for i, (lab, val) in enumerate(cards):
        x = 48 + i * 282
        d.rounded_rectangle([x, 592, x + 262, 700], 26, fill=(255, 255, 255, 18), outline=(196, 181, 253, 80))
        d.text((x + 26, 612), lab, font=font(18, True), fill=hx("#c4b5fd"))
        d.text((x + 26, 640), val, font=font(40, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(3).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i % 6) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=420, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
