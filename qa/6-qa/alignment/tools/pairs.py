#!/usr/bin/env python3
"""Before/after pairs: crop the same region of two shots, scale it, stack them with labels."""
import json, sys
from pathlib import Path
from PIL import Image, ImageDraw

before, after, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)
pairs = json.loads(Path(sys.argv[4]).read_text())
for p in pairs:
    shot = p['shot']
    a = Image.open(before / (shot + '.jpg')).convert('RGB')
    b = Image.open(after / (p.get('after_shot', shot) + '.jpg')).convert('RGB')
    box = tuple(p['box'])
    sc = p.get('scale', 2)
    ca = a.crop(box).resize(((box[2] - box[0]) * sc, (box[3] - box[1]) * sc), Image.NEAREST)
    cb = b.crop(tuple(p.get('after_box', box))).resize(((box[2] - box[0]) * sc, (box[3] - box[1]) * sc), Image.NEAREST)
    w, h = ca.size
    img = Image.new('RGB', (w, h * 2 + 44), (12, 14, 16))
    d = ImageDraw.Draw(img)
    d.text((8, 4), 'before: ' + p['label'], fill=(230, 200, 120))
    img.paste(ca, (0, 20))
    d.text((8, h + 24), 'after', fill=(140, 220, 150))
    img.paste(cb, (0, h + 44))
    img.save(out / (p['name'] + '.png'))
    print(p['name'])
