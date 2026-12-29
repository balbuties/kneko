"""One package for characters/: the character, her background and the colours of the page.

  python sketches/pack_character.py <id> <version> <look.json> <sheet.png> <day.png> <night.png> <colours.json> [maker]

look.json and sheet.png are like those in assets/looks. The two backgrounds repeat over the page, in
pixels of the same size as hers. colours.json has "day" and "night", each with background, text, soft,
surface, line and accent. Her name is in look.json. With the maker S, the file (not her name) ends in ".S".

It writes characters/<id>-v<version>[.<maker>].json and her line in characters/index.json. A version that is out
never changes: a new picture is a new version. Older files can stay for copies with an old list.
"""
import base64, hashlib, io, json, pathlib, re, sys
from PIL import Image

STATES = 38
FOLDER = pathlib.Path(__file__).resolve().parent.parent / "characters"


def png(picture):
    out = io.BytesIO()
    picture.save(out, "PNG", optimize=True)
    return out.getvalue()


def smallest(path):
    """The same pixels, with a palette where there are few enough colours."""
    picture = Image.open(path)
    full = picture.convert("RGBA")
    colours = full.getcolors(256)
    if colours and all(c[1][3] == 255 for c in colours):
        flat = full.convert("RGB").quantize(len(colours), dither=Image.Dither.NONE)
        if flat.convert("RGBA").tobytes() == full.tobytes():
            return png(flat), full
    if colours is None:
        colours = full.getcolors(300) or []
    solid = sorted({c[1] for c in colours if c[1][3]})
    if 0 < len(solid) < 256 and all(c[3] == 255 for c in solid):
        # Clear pixels are one more colour of the palette.
        places = {c: n + 1 for n, c in enumerate(solid)}
        flat = Image.new("P", full.size)
        flat.putpalette([0, 0, 0] + [v for c in solid for v in c[:3]])
        flat.putdata([places.get(c, 0) for c in full.getdata()])
        out = io.BytesIO()
        flat.save(out, "PNG", optimize=True, transparency=0)
        again = Image.open(io.BytesIO(out.getvalue())).convert("RGBA")
        cleared = Image.composite(full, Image.new("RGBA", full.size), full.getchannel("A"))
        if Image.composite(again, Image.new("RGBA", full.size), again.getchannel("A")).tobytes() == cleared.tobytes():
            return out.getvalue(), full
    return png(full), full


def main(id, version, look, sheet, day, night, colours, maker=""):
    version = int(version)
    assert re.fullmatch(r"[a-z0-9][a-z0-9-]{0,39}", id), "an id has small letters, digits and hyphens"
    look = json.loads(pathlib.Path(look).read_text("utf-8"))
    look = {k: look[k] for k in ("name", "size", "patch", "center")} | {"sulks": bool(look.get("sulks"))}
    colours = json.loads(pathlib.Path(colours).read_text("utf-8"))
    sheet_png, full = smallest(sheet)
    size, (_, _, w, h) = look["size"], look["patch"]
    assert full.width == size * 2 and full.height >= size + -(-STATES // (size * 2 // w)) * h, "the sheet does not fit the look"
    (day_png, day_full), (night_png, _) = smallest(day), smallest(night)

    assert re.fullmatch(r"[A-Za-z0-9]*", maker)
    file = f"{id}-v{version}" + (f".{maker}" if maker else "") + ".json"
    text = lambda data: base64.b64encode(data).decode()
    package = {"format": 1, "id": id, "version": version, "look": look, "colors": colours,
               "picture": text(sheet_png), "day": text(day_png), "night": text(night_png)}
    # No line end: git may change those, and the sum with them.
    data = json.dumps(package, ensure_ascii=False, separators=(",", ":")).encode()
    FOLDER.mkdir(exist_ok=True)
    (FOLDER / file).write_bytes(data)

    preview = Image.new("RGBA", (size, size), colours["day"]["background"])
    for y in range(0, size, day_full.height):
        for x in range(0, size, day_full.width):
            preview.paste(day_full, (x, y))
    preview.alpha_composite(full.crop((0, 0, size, size)))
    preview = preview.convert("RGB").resize((78, 78), Image.Resampling.LANCZOS).quantize(96)
    line = {"id": id, "name": look["name"], "version": version, "file": file, "size": len(data),
            "sha256": hashlib.sha256(data).hexdigest(), "preview": text(png(preview))}

    index = FOLDER / "index.json"
    listed = json.loads(index.read_text("utf-8"))["characters"] if index.exists() else []
    places = [c["id"] for c in listed]
    if id in places:
        listed[places.index(id)] = line
    else:
        listed.append(line)
    index.write_text(json.dumps({"format": 1, "characters": listed}, ensure_ascii=False, indent=1) + "\n", "utf-8", newline="\n")
    print(f"{look['name']} in {file}: {len(data) // 1024} KB, preview {len(line['preview'])} letters")


if __name__ == "__main__":
    if len(sys.argv) not in (8, 9):
        sys.exit(__doc__)
    main(*sys.argv[1:])
