// The backgrounds that scene.js draws by itself, as pictures that repeat without a seam, for the
// packages in characters/ (see pack_character.py).
//   node sketches/backgrounds.js <folder>
"use strict";
const fs = require("fs");
const path = require("path");
const zlib = require("zlib");

const source = fs.readFileSync(path.join(__dirname, "../ui/shared/scene.js"), "utf8").replace(/\r\n/g, "\n");
const start = source.indexOf("  function steadyRandom()");
const code = source.slice(start, source.indexOf("  function drawTiles("))
  // The rows end where the picture does: what sticks out comes back on the other side.
  .replace(/\b([wh]) \+ (15|step)\b/g, "$1")
  .replace("? -step / 2 : 0", "? step / 2 : 0");
const draw = new Function(code + "\nreturn { drawStars, drawMeadow, drawRoses };")();

function picture(w, h, ground, paint) {
  const px = Buffer.alloc(w * h * 3);
  let colour = [0, 0, 0];
  const c = {
    set fillStyle(v) {
      const n = /^#/.test(v) ? parseInt(v.slice(1), 16) : 0;
      colour = /^#/.test(v) ? [n >> 16, (n >> 8) & 255, n & 255] : v.match(/\d+/g).map(Number);
    },
    fillRect(x, y, a, b) {
      for (let j = y; j < y + b; j++) for (let i = x; i < x + a; i++) px.set(colour, ((((j % h) + h) % h) * w + (((i % w) + w) % w)) * 3);
    },
  };
  c.fillStyle = ground;
  c.fillRect(0, 0, w, h);
  if (paint) paint(c, w, h);
  const rows = Buffer.concat(Array.from({ length: h }, (_, y) => Buffer.concat([Buffer.from([0]), px.subarray(y * w * 3, (y + 1) * w * 3)])));
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const out = Buffer.alloc(body.length + 8);
    out.writeUInt32BE(data.length, 0);
    body.copy(out, 4);
    out.writeUInt32BE(zlib.crc32(body), body.length + 4);
    return out;
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(w, 0);
  head.writeUInt32BE(h, 4);
  head.set([8, 2, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), chunk("IHDR", head), chunk("IDAT", zlib.deflateSync(rows)), chunk("IEND", Buffer.alloc(0))]);
}

const folder = process.argv[2];
const all = {
  "plain-day": picture(32, 32, "#fff3f4"),
  "plain-night": picture(160, 160, "#1f1a2b", draw.drawStars),
  "meadow-day": picture(240, 240, "#96cea6", (c, w, h) => draw.drawMeadow(c, w, h, false)),
  "meadow-night": picture(240, 240, "#1c3a3e", (c, w, h) => draw.drawMeadow(c, w, h, true)),
  "roses-day": picture(272, 204, "#bfe3f7", (c, w, h) => draw.drawRoses(c, w, h, false)),
  "roses-night": picture(272, 204, "#1d3350", (c, w, h) => draw.drawRoses(c, w, h, true)),
};
for (const [name, png] of Object.entries(all)) fs.writeFileSync(path.join(folder, name + ".png"), png);
