// The pixel girl of the New Tab page: she stands in a ring of bookmarks, her eyes follow the
// pointer and she blushes when a bookmark is touched. Loaded only when a page shows her.
// Nothing here runs by itself: every picture is drawn after the pointer, a click or a new size.
// The three girls are original characters, drawn by this code on a grid of 64 x 64.
(function () {
  "use strict";

  var GIRLS = {
    cream: { hair: "#fbe3c8", dark: "#e2b48f", light: "#fff7ea", tip: "#f59ab0", ear: "#f7a8b8", eye: "#c9702b", eye2: "#f4b45c", line: "#5b3440", cloth: "#e5678c", cloth2: "#ffffff", clipColor: "#e5678c", cut: "long", clip: ["aa.aa", "aaaaa", "aaaaa", ".aaa.", "..a.."] },
    mint: { hair: "#8fd9c4", dark: "#56ab9b", light: "#c9f5e6", tip: "#8fd9c4", ear: "#ffc3b8", eye: "#a8466f", eye2: "#ee8db0", line: "#29474c", cloth: "#f6d365", cloth2: "#fffaf0", clipColor: "#f6d365", cut: "bob", clip: ["..a..", ".aaa.", "aaaaa", ".aaa.", ".a.a."] },
    night: { hair: "#3d3a5c", dark: "#28253f", light: "#6e69a0", tip: "#6fb7e8", ear: "#c98bb0", eye: "#2f7fc1", eye2: "#8fdcf5", line: "#191629", cloth: "#6fb7e8", cloth2: "#f3f6ff", clipColor: "#ffe08a", cut: "twin", clip: [".aaa.", "aa...", "aa...", "aa..a", ".aaa."] },
  };
  var SKIN = "#ffe6d8";
  var SKIN_DARK = "#f5c4b3";
  var WHITE = "#fffdfb";
  var GRID = 64;
  // States of the changing part in the sheet of a person's own picture, for day and for night.
  var SHY_STATE = 18;
  var STATES = 19;
  // How long a bookmark waits (ms) when she sulks, so that her face is seen before the page covers it.
  var SULK = 500;

  // The cat has a file of her own (siamese.js), with the same colours for the page around her.
  var CAT_GRID = 46;
  var CAT_COLORS = {
    day: { background: "#dcecf8", text: "#3a3347", soft: "#55556b", surface: "#fffaf3", line: "#c3d6e6", accent: "#2a66b8" },
    night: { background: "#141b33", text: "#eef2ff", soft: "#a9b4d6", surface: "#232c4d", line: "#36416a", accent: "#7cbcff" },
  };
  // So long (ms) she is seen yawning and falling asleep before the page of a bookmark covers her.
  var DOZE = 750;
  var waiting = null;

  function withCat(then) {
    if (window.mbSiamese) {
      then();
      return;
    }
    if (waiting) {
      waiting.push(then);
      return;
    }
    waiting = [then];
    var script = document.createElement("script");
    script.src = "/shared/siamese.js";
    script.addEventListener("load", function () { waiting.splice(0).forEach(function (f) { f(); }); });
    document.head.appendChild(script);
  }

  // A plain canvas in memory: these pictures are tiny, and the graphics card would keep copies.
  function context(canvas) {
    return canvas.getContext("2d", { willReadFrequently: true });
  }

  // ------------------------------------------------------------------
  // The three girls
  // ------------------------------------------------------------------

  function emptyLayer() {
    return new Array(GRID * GRID).fill(null);
  }

  function put(layer, x, y, color) {
    if (x >= 0 && y >= 0 && x < GRID && y < GRID) layer[y * GRID + x] = color;
  }

  function polygon(layer, points, color) {
    for (var y = 0; y < GRID; y++) {
      var middle = y + 0.5;
      var cuts = [];
      for (var i = 0; i < points.length; i++) {
        var a = points[i];
        var b = points[(i + 1) % points.length];
        if ((a[1] <= middle) !== (b[1] <= middle)) cuts.push(a[0] + (middle - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
      }
      cuts.sort(function (p, q) { return p - q; });
      for (var c = 0; c + 1 < cuts.length; c += 2) {
        for (var x = Math.round(cuts[c]); x < Math.round(cuts[c + 1]); x++) put(layer, x, y, color);
      }
    }
  }

  function bothSides(layer, points, color) {
    polygon(layer, points, color);
    polygon(layer, points.map(function (p) { return [GRID - p[0], p[1]]; }), color);
  }

  function insideHead(x, y) {
    return Math.pow((x + 0.5 - 32) / 23, 2) + Math.pow((y + 0.5 - 31) / 23, 2) <= 1;
  }

  // Darker pixels where a shape ends below.
  function shadeBelow(layer, color, from) {
    var old = layer.slice();
    for (var y = from; y < GRID - 1; y++) {
      for (var x = 0; x < GRID; x++) {
        if (old[y * GRID + x] && !old[(y + 1) * GRID + x]) layer[y * GRID + x] = color;
      }
    }
  }

  function lay(target, layer) {
    layer.forEach(function (color, i) { if (color) target[i] = color; });
  }

  function stamp(layer, x, y, art, colors) {
    art.forEach(function (row, j) {
      for (var i = 0; i < row.length; i++) {
        if (colors[row[i]]) put(layer, x + i, y + j, colors[row[i]]);
      }
    });
  }

  function drawEyes(all, g, look, shy) {
    [19, 37].forEach(function (x, right) {
      var top = 34;
      var i;
      var j;
      function inside(a, b) {
        return a >= 0 && a < 8 && b >= 0 && b < 9 && !((b === 0 || b === 8) && (a === 0 || a === 7));
      }
      for (j = 0; j < 9; j++) {
        for (i = 0; i < 8; i++) if (inside(i, j)) put(all, x + i, top + j, j < 2 ? "#eadfe6" : WHITE);
      }
      var ix = 2 + look[0];
      var iy = 1 + look[1];
      for (j = 0; j < 7; j++) {
        for (i = 0; i < 5; i++) {
          if ((j === 0 || j === 6) && (i === 0 || i === 4)) continue;
          if (!inside(ix + i, iy + j)) continue;
          var pupil = i > 0 && i < 4 && j > 1 && j < 4;
          put(all, x + ix + i, top + iy + j, j < 2 || pupil ? g.line : j > 3 ? g.eye2 : g.eye);
        }
      }
      if (inside(ix + 1, iy + 1)) {
        put(all, x + ix + 1, top + iy + 1, WHITE);
        put(all, x + ix + 1, top + iy + 2, WHITE);
      }
      if (inside(ix + 3, iy + 5)) put(all, x + ix + 3, top + iy + 5, WHITE);
      for (i = 0; i < 8; i++) put(all, x + i, top - 1, g.line);
      for (i = 2; i < 6; i++) {
        put(all, x + i, top - 2, g.dark);
        put(all, x + i, top + 9, SKIN_DARK);
      }
      var outer = right ? 8 : -1;
      put(all, x + outer, top - 1, g.line);
      put(all, x + outer, top, g.line);
      put(all, x + outer, top + 1, g.line);
      put(all, x + outer + (right ? 1 : -1), top - 1, g.line);
      for (i = 2; i < 7; i++) put(all, x + i, top - 5 - (shy ? 1 : 0) + ((right ? i > 4 : i < 4) ? 1 : 0), g.dark);
    });
  }

  function drawGirl(canvas, g, look, blush) {
    var all = emptyLayer();
    var layer = emptyLayer();
    var x;
    var y;
    var shy = blush === 2;

    // Hair behind.
    for (y = 0; y < GRID; y++) for (x = 0; x < GRID; x++) if (insideHead(x, y)) put(layer, x, y, g.dark);
    if (g.cut === "long") {
      bothSides(layer, [[9, 30], [32, 30], [32, 62], [13, 62], [8, 54]], g.dark);
      bothSides(layer, [[8, 50], [20, 52], [20, 62], [12, 62]], g.tip);
    } else if (g.cut === "bob") {
      bothSides(layer, [[9, 30], [32, 30], [32, 50], [11, 51], [8, 46]], g.dark);
    } else {
      bothSides(layer, [[9, 28], [14, 30], [13, 44], [9, 60], [2, 56], [1, 42]], g.hair);
      bothSides(layer, [[2, 50], [11, 50], [9, 60], [3, 57]], g.tip);
    }
    lay(all, layer);

    // Shoulders and neck.
    bothSides(all, [[32, 55], [25, 55], [15, 59], [13, 64], [32, 64]], g.cloth);
    bothSides(all, [[32, 60], [26, 55], [22, 57], [28, 64], [32, 64]], g.cloth2);
    polygon(all, [[28, 49], [36, 49], [37, 57], [32, 60], [27, 57]], SKIN_DARK);

    // Face.
    layer = emptyLayer();
    polygon(layer, [[14, 30], [16, 22], [48, 22], [50, 30], [49, 41], [45, 47], [37, 53], [34, 54], [30, 54], [27, 53], [19, 47], [15, 41]], SKIN);
    shadeBelow(layer, SKIN_DARK, 45);
    lay(all, layer);

    // Ears.
    bothSides(all, [[9, 23], [10, 4], [13, 3], [27, 13]], g.hair);
    bothSides(all, [[12, 18], [12.5, 8], [21, 14]], g.ear);

    // Hair in front.
    layer = emptyLayer();
    for (y = 8; y < 27; y++) for (x = 0; x < GRID; x++) if (insideHead(x, y)) put(layer, x, y, g.hair);
    bothSides(layer, [[9, 26], [17, 26], [17, 38], [15, 48], [12, 51], [10, 46]], g.hair);
    if (g.cut === "long") {
      bothSides(layer, [[17, 26], [25, 26], [20, 33], [17, 35]], g.hair);
      polygon(layer, [[24, 26], [33, 26], [28, 33]], g.hair);
      polygon(layer, [[31, 26], [41, 26], [36, 32]], g.hair);
    } else if (g.cut === "bob") {
      polygon(layer, [[15, 26], [49, 26], [48, 30], [43, 31], [41, 29], [37, 32], [33, 30], [28, 32], [24, 30], [20, 32], [16, 31]], g.hair);
    } else {
      polygon(layer, [[16, 26], [40, 26], [33, 29], [25, 33], [17, 35]], g.hair);
      polygon(layer, [[38, 26], [48, 26], [47, 35], [43, 31]], g.hair);
    }
    shadeBelow(layer, g.dark, 25);
    lay(all, layer);

    // Shine.
    for (x = 16; x < 48; x++) {
      y = Math.round(15 + Math.pow((x - 31.5) / 9, 2));
      if (y >= 23 || x % 7 === 3) continue;
      put(all, x, y, g.light);
      if (x % 7 !== 2 && x % 7 !== 4) put(all, x, y + 1, g.light);
    }
    stamp(all, 43, 22, g.clip, { a: g.clipColor });

    drawEyes(all, g, look, shy);

    // Cheeks: a little pink always, a lot when she is shy.
    var pink = ["#ffc9c4", "#ff9fae", "#ff7f9a"][blush];
    [17, 43].forEach(function (left) {
      var i;
      for (i = 0; i < 4; i++) {
        put(all, left + i, 45, pink);
        if (blush) put(all, left + i, 46, pink);
      }
      for (i = -1; shy && i < 5; i += 2) {
        put(all, left + i, 44, "#ff7f9a");
        put(all, left + i, 47, "#ff9fae");
      }
    });
    put(all, 32, 45, SKIN_DARK);
    if (shy) stamp(all, 29, 47, ["mmmmmm", ".rrrr.", "..rr.."], { m: g.line, r: "#e8607c" });
    else stamp(all, 28, 48, ["m..m..m", ".mm.mm."], { m: g.line });

    // One line around everything.
    var c = context(canvas);
    c.clearRect(0, 0, GRID, GRID);
    for (y = 0; y < GRID; y++) {
      for (x = 0; x < GRID; x++) {
        var color = all[y * GRID + x];
        if (!color) {
          var touches = (x > 0 && all[y * GRID + x - 1]) || (x < GRID - 1 && all[y * GRID + x + 1]) ||
            (y > 0 && all[(y - 1) * GRID + x]) || (y < GRID - 1 && all[(y + 1) * GRID + x]);
          if (!touches) continue;
          color = g.line;
        }
        c.fillStyle = color;
        c.fillRect(x, y, 1, 1);
      }
    }
  }

  // ------------------------------------------------------------------
  // A person's own picture: parts copied from one sheet (see src/looks.rs)
  // ------------------------------------------------------------------

  function drawOwn(canvas, own, sheet, look, blush, night) {
    var c = context(canvas);
    var size = own.size;
    var p = own.patch;
    c.clearRect(0, 0, size, size);
    c.drawImage(sheet, night ? size : 0, 0, size, size, 0, 0, size, size);
    var state = blush === 2 ? SHY_STATE : blush * 9 + (look[0] + 1) * 3 + look[1] + 1;
    var index = (night ? STATES : 0) + state;
    var columns = Math.floor(size * 2 / p[2]);
    c.clearRect(p[0], p[1], p[2], p[3]);
    c.drawImage(sheet, index % columns * p[2], size + Math.floor(index / columns) * p[3], p[2], p[3], p[0], p[1], p[2], p[3]);
  }

  // ------------------------------------------------------------------
  // Behind her: stars, a field of flowers, or roses. The same each time.
  // ------------------------------------------------------------------

  function steadyRandom() {
    var seed = 1;
    return function () {
      seed = (seed + 0x6D2B79F5) | 0;
      var t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  function dimmed(hex) {
    var v = [1, 3, 5].map(function (i) { return parseInt(hex.slice(i, i + 2), 16); });
    return "rgb(" + Math.floor(v[0] * 0.8) + "," + Math.floor(v[1] * 0.72) + "," + Math.floor(v[2] * 0.8) + ")";
  }

  function drawStars(c, w, h) {
    var random = steadyRandom();
    for (var n = w * h / 420; n > 0; n--) {
      var x = Math.floor(random() * w);
      var y = Math.floor(random() * h);
      var kind = random();
      c.fillStyle = kind < 0.6 ? "#4b4066" : kind < 0.9 ? "#8674a6" : "#ffe9c4";
      c.fillRect(x, y, 1, 1);
      if (kind > 0.95) {
        c.fillStyle = "#6d5c8c";
        c.fillRect(x - 1, y, 1, 1);
        c.fillRect(x + 1, y, 1, 1);
        c.fillRect(x, y - 1, 1, 1);
        c.fillRect(x, y + 1, 1, 1);
      }
    }
  }

  function drawMeadow(c, w, h, night) {
    var random = steadyRandom();
    function dot(x, y, color) {
      c.fillStyle = color;
      c.fillRect(x, y, 1, 1);
    }
    c.fillStyle = night ? "#1c3a3e" : "#96cea6";
    c.fillRect(0, 0, w, h);

    var grass = night
      ? ["#224749", "#183236", "#28524f", "#2f5e57", "#224749"]
      : ["#88c29e", "#7db797", "#a4d8b0", "#b2e0b8", "#88c29e"];
    var n;
    for (n = w * h / 16; n > 0; n--) {
      var blade = grass[Math.floor(random() * 5)];
      var length = 2 + Math.floor(random() * 5);
      var lean = random() < 0.5 ? -1 : 1;
      var gx = Math.floor(random() * w);
      var gy = Math.floor(random() * h);
      for (var i = 0; i < length; i++) {
        dot(gx, gy - i, blade);
        if (i % 2 && random() < 0.6) gx += lean;
      }
    }

    // Petals, then the colours of petal, shade and middle.
    var kinds = [
      [6, "#ffd45c", "#f6b83e", "#e8973a"],
      [5, "#d98ce4", "#b862c6", "#ffcf5c"],
      [5, "#ff9db8", "#ea6a92", "#ffd873"],
      [9, "#fffdf8", "#d8d0ea", "#ffcf50"],
      [5, "#dcc4f2", "#b795d8", "#fff2b8"],
      [8, "#ffe08a", "#f3b545", "#dd8f34"],
    ];
    if (night) kinds = kinds.map(function (k) { return [k[0]].concat(k.slice(1).map(dimmed)); });
    var flowers = [];
    for (var fy = 0; fy < h + 15; fy += 15) {
      for (var fx = 0; fx < w + 15; fx += 15) {
        var keep = random() < 0.74;
        var at = [fx + Math.floor(random() * 15), fy + Math.floor(random() * 15), 3 + random() * 3.6, kinds[Math.floor(random() * kinds.length)]];
        if (keep) flowers.push(at);
      }
    }
    flowers.sort(function (a, b) { return a[1] - b[1]; }).forEach(function (f) {
      var turn = random() * 6.28;
      var petals = f[3][0];
      var r = f[2];
      var reach = Math.ceil(r) + 1;
      function wave(x, y) { return Math.cos(Math.atan2(y, x) * petals + turn); }
      function hit(x, y) { return Math.hypot(x, y) <= r - 1 + (wave(x, y) > -0.2 ? 1 : 0); }
      var x;
      var y;
      for (y = -reach; y <= reach + 1; y++) {
        for (x = -reach; x <= reach; x++) {
          if (!hit(x, y) && (hit(x, y - 1) || hit(x - 1, y) || hit(x + 1, y))) dot(f[0] + x, f[1] + y, night ? "#142c31" : "#6fa98a");
        }
      }
      for (y = -reach; y <= reach; y++) {
        for (x = -reach; x <= reach; x++) {
          if (!hit(x, y)) continue;
          var far = Math.hypot(x, y);
          dot(f[0] + x, f[1] + y, far <= Math.max(1, r * 0.32) ? f[3][3] : wave(x, y) < 0.1 && far > r * 0.35 ? f[3][2] : f[3][1]);
        }
      }
    });

    var petalColors = night ? ["#8d8aa6", "#94804f", "#8f6a86"] : ["#fffdf8", "#ffd45c", "#ffb3c8"];
    for (n = w * h / 260; n > 0; n--) {
      c.fillStyle = petalColors[Math.floor(random() * 3)];
      c.fillRect(Math.floor(random() * w), Math.floor(random() * h), 2, 2);
    }
    // Fireflies.
    for (n = night ? w * h / 1500 : 0; n > 0; n--) {
      var lx = Math.floor(random() * w);
      var ly = Math.floor(random() * h);
      dot(lx - 1, ly, "#7f8a55");
      dot(lx + 1, ly, "#7f8a55");
      dot(lx, ly - 1, "#7f8a55");
      dot(lx, ly + 1, "#7f8a55");
      dot(lx, ly, "#fff3a6");
    }
  }

  // Cream roses with their leaves on light blue.
  function drawRoses(c, w, h, night) {
    var random = steadyRandom();
    // Petals from their edge inwards (light, middle, shade, line), then the heart, the leaves and the shadow.
    var cream = ["#fffdf4", "#fbf1d9", "#ecdcb6", "#cfb98a"];
    var warm = ["#fff4d3", "#f7e2ac", "#e6c987", "#c39d5a"];
    var leaf = ["#a5d692", "#74b56f", "#4c8d5a"];
    var ground = night ? "#1d3350" : "#bfe3f7";
    var under = night ? "#14253d" : "#8fc0de";
    if (night) {
      cream = ["#f0e6d6", "#d8ccbc", "#b0a4a2", "#79718a"];
      warm = ["#e8d5ae", "#cdb588", "#a58c68", "#7c6858"];
      leaf = ["#5f9180", "#3f6f69", "#2b5257"];
    }
    function dot(x, y, color) {
      c.fillStyle = color;
      c.fillRect(x, y, 1, 1);
    }
    c.fillStyle = ground;
    c.fillRect(0, 0, w, h);

    // Soft light in the blue.
    var n;
    var air = night ? ["#223b5b", "#192d48"] : ["#cdeafa", "#b2dbf2"];
    for (n = w * h / 70; n > 0; n--) {
      c.fillStyle = air[Math.floor(random() * 2)];
      c.fillRect(Math.floor(random() * w), Math.floor(random() * h), 2 + Math.floor(random() * 3), 1);
    }

    // `paint(x, y, color)` gets every pixel of the shape, so that its shadow can be drawn first.
    function drawLeaf(paint, x, y, angle, length) {
      var dx = Math.cos(angle);
      var dy = Math.sin(angle);
      for (var j = -length; j <= length; j++) {
        for (var i = -length; i <= length; i++) {
          var along = (i * dx + j * dy) / length;
          var side = j * dx - i * dy;
          if (along < 0 || along > 1) continue;
          var wide = length * 0.36 * Math.sin(Math.PI * Math.pow(along, 0.8));
          if (Math.abs(side) > wide) continue;
          paint(x + i, y + j, Math.abs(side) < 0.5 ? leaf[2] : side < 0 ? leaf[0] : leaf[1]);
        }
      }
    }
    function drawPetals(paint, x, y, r, turn, count, away, size, colors) {
      for (var k = 0; k < count; k++) {
        var angle = turn + k * 6.283 / count;
        var dx = Math.cos(angle);
        var dy = Math.sin(angle);
        var reach = Math.ceil(r * (away + size));
        for (var j = -reach; j <= reach; j++) {
          for (var i = -reach; i <= reach; i++) {
            var px = i - dx * r * away;
            var py = j - dy * r * away;
            var far = Math.hypot(px, py) / (r * size);
            if (far > 1) continue;
            var out = (px * dx + py * dy) / (r * size);
            var rim = 1 - 1.25 / (r * size);
            paint(x + i, y + j, colors[far > rim ? (out > 0.3 ? 0 : 3) : out > 0.15 ? 1 : 2]);
          }
        }
      }
    }
    function drawRose(paint, x, y, r, turn) {
      drawPetals(paint, x, y, r, turn, 5, 0.55, 0.52, cream);
      drawPetals(paint, x, y, r, turn + 0.7, 5, 0.32, 0.4, cream);
      drawPetals(paint, x, y, r, turn + 0.2, 3, 0.15, 0.27, warm);
      // The rolled heart.
      var heart = Math.max(1.5, r * 0.2);
      for (var j = -Math.ceil(heart); j <= heart; j++) {
        for (var i = -Math.ceil(heart); i <= heart; i++) {
          var far = Math.hypot(i, j);
          if (far <= heart) paint(x + i, y + j, warm[(Math.floor(far * 0.9 + Math.atan2(j, i) / 6.283 + 1) % 2) ? 3 : 1]);
        }
      }
    }

    var step = 34;
    var roses = [];
    for (var ry = 0; ry < h + step; ry += step) {
      for (var rx = (ry / step) % 2 ? -step / 2 : 0; rx < w + step; rx += step) {
        roses.push([Math.floor(rx + random() * 14), Math.floor(ry + random() * 14), random() < 0.62 ? 10 + random() * 5 : 5 + random() * 2, random() * 6.283]);
      }
    }
    roses.sort(function (a, b) { return a[1] - b[1]; }).forEach(function (f) {
      function whole(paint) {
        for (var k = 0; k < 3; k++) drawLeaf(paint, f[0], f[1], f[3] + 0.4 + k * 2.1, Math.round(f[2] * 1.5));
        drawRose(paint, f[0], f[1], f[2], f[3]);
      }
      whole(function (x, y) { dot(x + 1, y + 2, under); });
      whole(dot);
    });

    // Loose petals, and small lights as between the roses of a garden.
    for (n = w * h / 700; n > 0; n--) {
      var lx = Math.floor(random() * w);
      var ly = Math.floor(random() * h);
      dot(lx, ly, cream[0]);
      dot(lx + 1, ly, cream[1]);
      dot(lx + 1, ly + 1, cream[2]);
    }
    for (n = w * h / (night ? 1300 : 2200); n > 0; n--) {
      var gx = Math.floor(random() * w);
      var gy = Math.floor(random() * h);
      c.fillStyle = night ? "#8b8f7a" : "#fff6c9";
      c.fillRect(gx - 1, gy, 3, 1);
      c.fillRect(gx, gy - 1, 1, 3);
      dot(gx, gy, night ? "#fff3a6" : "#ffffff");
    }
  }

  // ------------------------------------------------------------------
  // The background of a downloaded character repeats over the page.
  // ------------------------------------------------------------------

  function drawTiles(c, w, h, tile) {
    for (var y = 0; y < h; y += tile.height) {
      for (var x = 0; x < w; x += tile.width) c.drawImage(tile, x, y);
    }
  }

  // The colours of the page around her, instead of those in the style sheet.
  function setColors(el, own, scene) {
    ["day", "night"].forEach(function (time) {
      var c = own && own.colors ? own.colors[time] : scene === "siamese" ? CAT_COLORS[time] : null;
      [["", "background"], ["-text", "text"], ["-soft", "soft"], ["-surface", "surface"], ["-hover", "line"], ["-line", "line"], ["-line-strong", "soft"], ["-accent", "accent"]].forEach(function (p) {
        if (c) el.style.setProperty("--scene-" + time + p[0], c[p[1]]);
        else el.style.removeProperty("--scene-" + time + p[0]);
      });
    });
  }

  // ------------------------------------------------------------------
  // The pointer as a lamp: dark far away, clear and warm near it
  // ------------------------------------------------------------------

  var DITHER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map(function (v) { return (v + 0.5) / 16; });
  var DARK_STEPS = 22;
  var WARM_STEPS = 12;

  function ink(r, g, b, a) {
    return ((Math.round(a * 255) << 24) | (b << 16) | (g << 8) | r) >>> 0;
  }

  // `lit`: x, y and radius of a second light, or null.
  function drawLamp(c, image, atX, atY, far, night, lit) {
    var w = image.width;
    var h = image.height;
    var near = far * 0.3;
    var out = new Uint32Array(image.data.buffer);
    var dark = [];
    var warm = [];
    var k;
    for (k = 0; k <= DARK_STEPS; k++) dark.push(night ? ink(6, 6, 20, 0.8 * k / DARK_STEPS) : ink(44, 30, 78, 0.58 * k / DARK_STEPS));
    for (k = 0; k <= WARM_STEPS; k++) warm.push(ink(255, 206, 120, (night ? 0.3 : 0.32) * k / WARM_STEPS));
    for (var y = 0; y < h; y++) {
      for (var x = 0; x < w; x++) {
        var away = Math.sqrt((x - atX) * (x - atX) + (y - atY) * (y - atY));
        // Clear, not warm: her own colours show.
        if (lit) away = Math.min(away, near + Math.max(0, Math.sqrt((x - lit[0]) * (x - lit[0]) + (y - lit[1]) * (y - lit[1])) - lit[2]));
        var grain = DITHER[(y & 3) * 4 + (x & 3)];
        if (away < near) {
          out[y * w + x] = warm[Math.min(WARM_STEPS, Math.floor((1 - away / near) * WARM_STEPS + grain))];
        } else {
          var t = Math.min(1, (away - near) / (far - near));
          out[y * w + x] = dark[Math.min(DARK_STEPS, Math.floor(t * t * (3 - 2 * t) * DARK_STEPS + grain))];
        }
      }
    }
    c.putImageData(image, 0, 0);
  }

  // ------------------------------------------------------------------
  // On the New Tab page
  // ------------------------------------------------------------------

  // `root`: the page. `above`: the element that she stands under, the search. `hooks.icon(link)` draws the
  // icon of a bookmark, `hooks.open(link, inBackground)` opens it.
  function create(root, above, hooks) {
    var box = document.createElement("div");
    var face = document.createElement("canvas");
    var lamp = document.createElement("canvas");
    var field = document.createElement("canvas");
    box.className = "scene";
    face.className = "scene-face";
    lamp.className = "scene-lamp";
    field.className = "scene-field";
    [face, lamp, field].forEach(function (c) { c.setAttribute("aria-hidden", "true"); });
    box.append(face, lamp);
    above.insertAdjacentElement("afterend", box);
    root.prepend(field);

    var cat = null; // the Siamese cat, once she was shown
    var opts = null; // what the page shows now; null while it is hidden
    var sheet = null;
    var sheetUrl = "";
    var tile = null;
    var tileUrl = "";
    var look = [0, 0];
    var blush = 0;
    var hovered = false;
    var timer = 0;
    var leaving = 0;
    var frame = 0;
    var pointer = null;
    var drawnFace = "";
    var drawnField = "";
    var drawnLinks = "";
    var lampImage = null;
    // Also when the sidebar opens or a toolbar row comes.
    var resized = new ResizeObserver(onResize);

    function isCat() { return opts.scene === "siamese"; }
    function gridSize() { return isCat() ? CAT_GRID : opts.own ? opts.own.size : GRID; }
    // "meadow", "roses", "picture" (it came with her), "paws" or "plain": the flat colour, with stars by night.
    function backdrop() {
      if (isCat()) return "paws";
      var name = opts.own && opts.own.backdrop;
      if (name === "picture") return opts.own.tiles ? name : "plain";
      return name === "meadow" || name === "roses" ? name : "plain";
    }

    // Width of one drawn pixel on the screen.
    function cellSize() {
      return backdrop() !== "plain" && backdrop() !== "paws" ? Math.max(1, face.getBoundingClientRect().width / gridSize()) : 4;
    }

    function drawFace() {
      if (!opts || (opts.own && !sheet)) return;
      if (isCat()) {
        withCat(function () {
          if (!opts || !isCat()) return;
          if (!cat) cat = window.mbSiamese.create(root, face);
          cat.show({ night: opts.night, sound: opts.sound });
        });
        return;
      }
      var key = [opts.scene, opts.night, look, blush].join();
      if (key === drawnFace) return;
      drawnFace = key;
      if (opts.own) drawOwn(face, opts.own, sheet, blush === 2 ? [0, 0] : look, blush, opts.night);
      else drawGirl(face, GIRLS[opts.scene], blush === 2 ? [-1, 1] : look, blush);
    }

    // True once the background that came with her can be drawn.
    function hasTile() {
      var url = opts.own.tiles[opts.night ? "night" : "day"];
      if (url === tileUrl) return !!tile;
      tile = null;
      tileUrl = url;
      var picture = new Image();
      picture.onload = function () {
        if (tileUrl !== url || !opts) return;
        tile = picture;
        drawField();
      };
      picture.src = url;
      return false;
    }

    function drawField() {
      if (opts.backdrop && backdrop() === "picture" && !hasTile()) return;
      if (opts.backdrop && isCat() && !window.mbSiamese) {
        withCat(function () { if (opts) drawField(); });
        return;
      }
      var empty = !opts.backdrop || (backdrop() === "plain" && !opts.night);
      var area = root.getBoundingClientRect();
      var cell = cellSize();
      var w = empty ? 0 : Math.ceil(area.width / cell);
      var h = empty ? 0 : Math.ceil(area.height / cell);
      var key = [w, h, opts.night, backdrop(), backdrop() === "picture" ? tileUrl : ""].join();
      if (key === drawnField) return;
      drawnField = key;
      field.width = w;
      field.height = h;
      if (empty) return;
      field.style.width = w * cell + "px";
      field.style.height = h * cell + "px";
      if (backdrop() === "meadow") drawMeadow(context(field), w, h, opts.night);
      else if (backdrop() === "roses") drawRoses(context(field), w, h, opts.night);
      else if (backdrop() === "paws") window.mbSiamese.drawBackdrop(context(field), w, h, opts.night);
      else if (backdrop() === "picture") drawTiles(context(field), w, h, tile);
      else drawStars(context(field), w, h);
    }

    function drawLight() {
      if (!opts.light) {
        lampImage = null;
        lamp.width = lamp.height = 0;
        return;
      }
      var area = root.getBoundingClientRect();
      var cell = cellSize();
      var w = Math.ceil(area.width / cell);
      var h = Math.ceil(area.height / cell);
      if (!lampImage || lampImage.width !== w || lampImage.height !== h) {
        lamp.width = w;
        lamp.height = h;
        lamp.style.width = w * cell + "px";
        lamp.style.height = h * cell + "px";
        lampImage = new ImageData(w, h);
      }
      var her = face.getBoundingClientRect();
      var at = pointer || [her.left + her.width / 2, her.top + her.height / 2];
      var far = Math.max(250, Math.min(area.width, area.height) * 0.5) / cell;
      drawLamp(context(lamp), lampImage, Math.floor((at[0] - area.left) / cell), Math.floor((at[1] - area.top) / cell), far, opts.night, sulking() ? [(her.left - area.left + her.width * opts.own.center[0]) / cell, (her.top - area.top + her.height * opts.own.center[1]) / cell, her.width * 0.32 / cell] : null);
    }

    function follow() {
      if (!pointer) return;
      var her = face.getBoundingClientRect();
      var center = opts.own ? opts.own.center : [0.5, 0.6];
      var dx = pointer[0] - (her.left + her.width * center[0]);
      var dy = pointer[1] - (her.top + her.height * center[1]);
      var away = Math.hypot(dx, dy) || 1;
      var turn = Math.min(1, away / 100);
      look = [Math.round((opts.own ? 1.4 : 2) * dx / away * turn), Math.round((opts.own ? 1.3 : 1.4) * dy / away * turn)];
    }

    // One picture per frame, however often the pointer moves.
    function onPointer(e) {
      pointer = [e.clientX, e.clientY];
      if (frame) return;
      frame = requestAnimationFrame(function () {
        frame = 0;
        if (!opts) return;
        if (isCat()) {
          if (cat) cat.pointer(pointer[0], pointer[1]);
        } else {
          follow();
          drawFace();
        }
        if (opts.light) drawLight();
      });
    }

    function onResize() {
      if (!opts) return;
      drawField();
      drawLight();
    }

    // Her mad face is for the moment in which the pointer is on a bookmark: it needs a light of its own.
    function sulking() { return blush === 2 && !!opts.own && !!opts.own.sulks; }

    function setBlush(level) {
      if (!opts || isCat()) return;
      var before = sulking();
      blush = level;
      drawFace();
      if (opts.light && sulking() !== before) drawLight();
    }

    // Very shy for a moment, then calm again.
    function shy() {
      if (opts && isCat()) {
        if (cat) cat.sleep();
        return;
      }
      clearTimeout(timer);
      setBlush(2);
      timer = setTimeout(function () {
        setBlush(1);
        timer = setTimeout(function () { setBlush(hovered ? 1 : 0); }, 700);
      }, 2400);
    }

    function renderLinks(links) {
      var key = JSON.stringify(links);
      if (key === drawnLinks) return;
      drawnLinks = key;
      box.querySelectorAll(".scene-link").forEach(function (a) { a.remove(); });
      links.forEach(function (link, i) {
        var a = document.createElement("a");
        a.className = "link scene-link";
        a.href = link.url;
        a.title = link.url;
        a.draggable = false;
        a.style.setProperty("--a", (i * 360 / links.length - 90) + "deg");
        var name = document.createElement("span");
        name.className = "name";
        name.textContent = link.title;
        a.append(hooks.icon(link), name);
        a.addEventListener("pointerenter", function () {
          hovered = true;
          if (blush === 0) setBlush(1);
        });
        a.addEventListener("pointerleave", function () {
          hovered = false;
          if (blush === 1) setBlush(0);
        });
        // At the press, so that it is seen before the page opens.
        a.addEventListener("pointerdown", function (e) { if (e.button < 2) shy(); });
        a.addEventListener("click", function (e) {
          e.preventDefault();
          if (e.detail === 0) shy();
          var inBackground = e.ctrlKey || e.metaKey;
          var stays = opts && (isCat() ? DOZE : opts.own && opts.own.sulks ? SULK : 0);
          if (inBackground || !stays) {
            hooks.open(link, inBackground);
            return;
          }
          shy();
          clearTimeout(leaving);
          leaving = setTimeout(function () {
            hooks.open(link, false);
          }, stays);
        });
        a.addEventListener("auxclick", function (e) {
          if (e.button !== 1) return;
          e.preventDefault();
          hooks.open(link, true);
        });
        box.append(a);
      });
    }

    function loadSheet(own) {
      if (!own) {
        sheet = null;
        sheetUrl = "";
        return;
      }
      if (own.url === sheetUrl) return;
      sheet = null;
      sheetUrl = own.url;
      var picture = new Image();
      picture.onload = function () {
        if (sheetUrl !== own.url) return;
        sheet = picture;
        drawnFace = "";
        drawFace();
      };
      picture.src = own.url;
    }

    return {
      // next: scene, own (or null), night, light, backdrop (hers, not a picture or gradient), links
      show: function (next) {
        var first = !opts;
        // The address changes with a newer version of her.
        var changed = first || opts.scene !== next.scene || (next.own ? next.own.url : "") !== sheetUrl;
        opts = next;
        if (cat && !isCat()) cat.hide();
        box.hidden = false;
        root.dataset.scene = backdrop();
        root.dataset.sceneMode = next.night ? "night" : "day";
        root.toggleAttribute("data-scene-light", next.light);
        if (changed) {
          face.width = face.height = gridSize();
          // She grows in steps that keep her pixels even.
          box.style.setProperty("--step", gridSize() / (isCat() ? window.devicePixelRatio || 1 : gridSize() > 100 ? 4 : 2) + "px");
          root.dataset.sceneSize = opts.own || isCat() ? "large" : "small";
          drawnFace = "";
          look = [0, 0];
          loadSheet(next.own);
          setColors(root, next.own, next.scene);
        }
        if (first) {
          clearTimeout(timer);
          blush = 0;
          hovered = false;
          window.addEventListener("pointermove", onPointer, { passive: true });
          resized.observe(root);
        }
        renderLinks(next.links);
        drawFace();
        drawField();
        drawLight();
      },
      // Lets go of the pictures: the page can stay hidden for hours.
      hide: function () {
        if (!opts) return;
        opts = null;
        if (cat) cat.hide();
        box.hidden = true;
        clearTimeout(timer);
        clearTimeout(leaving); // it would open in the tab that is shown now
        window.removeEventListener("pointermove", onPointer);
        resized.disconnect();
        [face, lamp, field].forEach(function (c) { c.width = c.height = 0; });
        lampImage = sheet = tile = null;
        drawnFace = drawnField = sheetUrl = tileUrl = "";
        setColors(root, null);
        delete root.dataset.scene;
        delete root.dataset.sceneMode;
        delete root.dataset.sceneSize;
        root.removeAttribute("data-scene-light");
      },
    };
  }

  window.mbScene = {
    create: create,
    setColors: setColors,
    // Her picture alone, for the preview in Settings.
    paint: function (canvas, scene, own, night) {
      canvas.dataset.who = scene;
      if (scene === "siamese") {
        delete canvas.dataset.own;
        withCat(function () { if (canvas.dataset.who === scene) window.mbSiamese.paint(canvas); });
        return;
      }
      if (!own) {
        canvas.width = canvas.height = GRID;
        drawGirl(canvas, GIRLS[scene] || GIRLS.cream, [0, 0], 0);
        return;
      }
      var picture = new Image();
      picture.onload = function () {
        if (canvas.dataset.own !== own.url) return;
        canvas.width = canvas.height = own.size;
        drawOwn(canvas, own, picture, [0, 0], 0, night);
      };
      canvas.dataset.own = own.url;
      picture.src = own.url;
    },
  };
})();
