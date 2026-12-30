// The Siamese cat of the New Tab page. Her eyes follow the pointer, a click on her head pets
// her, and she falls asleep when a bookmark is pressed. Loaded only when a page shows her.
// Her shape follows a bead picture by an unknown maker, 34 x 35 beads (see THIRD-PARTY-NOTICES.md). She moves only for a few seconds after the pointer did.
(function () {
  "use strict";

  var N = 46; // beads of the picture, with room for hearts and sleep
  var LEFT = 6;
  var TOP = 8;
  var INK = { k: "#2b191d", d: "#533430", m: "#7c5144", t: "#cda481", s: "#e9d1b2", c: "#fcefd9", w: "#ffffff", p: "#ee7f7c", P: "#f7aa98", b: "#58a8f5", B: "#2f6fc6", n: "#f2919a", u: "#7a2434" };
  var GLOVE = { k: "#4d4463", w: "#ffffff", v: "#cfc6e4", b: "#58a8f5", B: "#2f6fc6" };
  var BLUE = ["#2b5fcb", "#4d9cf8", "#4d9cf8", "#a6e0ff"];
  var PUPIL = "#14173a";
  var WHITE = "#ffffff";
  var CAT = [
    "..................................",
    "..........................kk......",
    ".........................kmmk.....",
    "........................kddmk.....",
    ".....kkk...............kdddmmk....",
    "....kmmmkkkkkk.....kkkkddddmmk....",
    "....kmmmkdmmmmkkkkkssssskkddmk....",
    "...kmdmmkdmddmmmmcsssscsssddmk....",
    "...kmmdkkdmddddmmscsscccscmddk....",
    "..kdmmmk.kdppdddmsccssccsccmdk....",
    "..kmddk..kdpPpdddscccsccccccdk....",
    "..kdmmk..kdpPPpddccccccccccddk....",
    "..kmddk...kdpPpddcccccccccdddk....",
    "..kdmmk...kddpdddcccccccccddck....",
    "..kdddk....kdddttmdkkmtttttkwk....",
    "..kdmmmk...kssscmdkkkkmmmmkktkkk..",
    "..kmmdddkkkkssccmkmkkkmmmmddttk...",
    "...kdddkkcskccccmmmmkkmmmmmmdkkk..",
    "...kssksssckssscmmmkkkmmmmmmmk....",
    "....kkssscckscckkmmddmmmkkmmtk....",
    "....kcssccsccccwwttttmmmmmmtk.....",
    "...kscsccsscccckkkswwttttttk......",
    "...ksccccsscccccsswwwwwwkkk.......",
    "...ksccccscccscccccccccsk.........",
    "...ksscccscccscsscccwcssck........",
    "..kssscccscccccsssswwsccckk.......",
    "..kmmmmccwwwccccsskwckmmmmdk......",
    "..ktmttccwwwwccccckkkkmmmmmk......",
    "..kmddddwwckkkmdmdmk..kmmdmk......",
    "..kmmmmdkkk...kmmmmmk.kddmmk......",
    "..kmmmmkkkk...kdmmmmk..kkkk.......",
    "..kmmmk........kmddmk.............",
    "...kkk.........kddmk..............",
    "................kkk...............",
    "..................................",
  ];
  var LYING = [
    "kttttttccccccccccccccccck.",
    "kmmmmmmmsssssssssskkkkkkkk",
    ".kkkkkkkkkkkkkkkkkmmmkmmmk",
    "..................kdmdkdmk",
    "...................kkk.kkk",
  ];
  var HAND = [".......kbbBk", "......kkbbBk", "....kkwwkkk.", "..kkwwwwwwk.", ".kwwwwwwwwvk", "kwwwvwwvwwvk", "kwwvkwvkwvk.", ".kk.kk.kk..."];
  var HEARTS = [["r.r", "rrr", ".r."], [".r.r.", "rlrrr", "rrrrr", ".rrr.", "..r.."]];
  var ZS = [["zzz", ".z.", "zzz"], ["zzzz", "..z.", ".z..", "zzzz"]];

  // ------------------------------------------------------------------
  // Drawing: `s` is the list of beads, a colour or null
  // ------------------------------------------------------------------

  function put(s, x, y, color) {
    if (x >= 0 && y >= 0 && x < N && y < N) s[y * N + x] = color;
  }

  function line(s, x, y, length, color) {
    for (var i = 0; i < length; i++) put(s, x + i, y, color);
  }

  function stamp(s, rows, x, y, colors) {
    rows.forEach(function (row, r) {
      for (var i = 0; i < row.length; i++) {
        if (colors[row[i]]) put(s, x + i, y + r, colors[row[i]]);
      }
    });
  }

  function drawEyes(s, x, y, o) {
    var j;
    for (j = 14; j < 20; j++) line(s, x + 17, y + j, 5, INK.m);
    for (j = 13; j < 18; j++) line(s, x + 26, y + j, 2, INK.m);
    if (o.eyes !== "open") {
      var up = o.eyes === "happy";
      line(s, x + 18, y + (up ? 16 : 18), 3, INK.k);
      put(s, x + 17, y + 17, INK.k);
      put(s, x + 21, y + 17, INK.k);
      line(s, x + 26, y + (up ? 15 : 16), 2, INK.k);
      put(s, x + 25, y + (up ? 16 : 15), INK.k);
      return;
    }
    line(s, x + 18, y + 14, 3, INK.k);
    line(s, x + 18, y + 19, 3, INK.k);
    for (j = 0; j < 4; j++) {
      put(s, x + 17, y + 15 + j, INK.k);
      put(s, x + 21, y + 15 + j, INK.k);
      line(s, x + 18, y + 15 + j, 3, BLUE[j]);
    }
    line(s, x + 26, y + 13, 2, INK.k);
    for (j = 0; j < 3; j++) line(s, x + 26, y + 14 + j, 2, BLUE[j > 1 ? 3 : j]);
    line(s, x + 26, y + 17, 2, INK.k);
    // One choice for both eyes, so that they always look the same way.
    var right = o.look[0] >= 0 ? 1 : 0;
    var down = o.look[1] > 0.3 ? 1 : 0;
    for (j = 0; j < 3; j++) line(s, x + 18 + (o.wide ? 0 : right), y + 15 + down + j, o.wide ? 3 : 2, PUPIL);
    for (j = 0; j < 2; j++) put(s, x + 26 + right, y + 14 + down + j, PUPIL);
    if (o.wide) {
      line(s, x + 26, y + 15 + down, 2, PUPIL);
      put(s, x + 20, y + 17 + down, WHITE);
    }
    put(s, x + 18, y + 15, WHITE);
    put(s, x + 26, y + 14, WHITE);
  }

  function drawHead(s, x, y, o) {
    drawEyes(s, x, y, o);
    line(s, x + 24, y + 18, 2, INK.n);
    if (o.blush) {
      line(s, x + 18, y + 21, 3, INK.p);
      line(s, x + 19, y + 22, 2, INK.P);
    }
    if (o.mouth === "meow") stamp(s, ["kuuk", ".nn."], x + 23, y + 19, INK);
    else if (o.mouth === "yawn") stamp(s, ["kuuk", "kuuk", "knnk", ".kk."], x + 23, y + 19, INK);
    else if (o.mouth === "smile") stamp(s, ["k.kk.k", ".k..k."], x + 22, y + 19, INK);
  }

  function drawCat(s, o) {
    var r;
    if (o.lying) {
      for (r = 0; r < 27; r++) stamp(s, [CAT[r]], LEFT, TOP + 5 + r + (r < 23 ? o.dy : 0), INK);
      stamp(s, LYING, LEFT + 2, TOP + 31, INK);
      drawHead(s, LEFT, TOP + 5 + o.dy, o);
      return;
    }
    // When she breathes or is petted, only the upper part moves.
    for (r = o.dy ? 24 : 0; r < CAT.length; r++) stamp(s, [CAT[r]], LEFT, TOP + r, INK);
    for (r = 0; o.dy && r < 24; r++) stamp(s, [CAT[r]], LEFT, TOP + 1 + r, INK);
    drawHead(s, LEFT, TOP + o.dy, o);
  }

  function show(canvas, s) {
    var c = canvas.getContext("2d", { willReadFrequently: true });
    c.clearRect(0, 0, N, N);
    for (var i = 0; i < s.length; i++) {
      if (!s[i]) continue;
      c.fillStyle = s[i];
      c.fillRect(i % N, Math.floor(i / N), 1, 1);
    }
  }

  function beads() { return new Array(N * N).fill(null); }

  // Paws on the page, and stars by night.
  function drawBackdrop(c, w, h, night) {
    var seed = 7;
    function random() {
      seed = seed * 16807 % 2147483647;
      return seed / 2147483647;
    }
    var row = 0;
    c.fillStyle = night ? "#1c2543" : "#cfe2f1";
    for (var y = 4; y < h; y += 19) {
      for (var x = row % 2 ? 3 : 16; x < w; x += 27) {
        if (random() > 0.7) continue;
        var px = x + Math.floor(random() * 6);
        var py = y + Math.floor(random() * 6);
        [[1, 3, 4, 3], [2, 2, 2, 1], [0, 1, 1, 2], [2, 0, 1, 1], [3, 0, 1, 1], [5, 1, 1, 2]].forEach(function (p) { c.fillRect(px + p[0], py + p[1], p[2], p[3]); });
      }
      row++;
    }
    for (var n = night ? w * h / 330 : 0; n > 0; n--) {
      c.fillStyle = random() < 0.3 ? "#fff3c9" : "#7f8fc4";
      c.fillRect(Math.floor(random() * w), Math.floor(random() * h), 1, 1);
    }
  }

  // ------------------------------------------------------------------
  // Her voice: a real cat, read when she is petted. The engine's sound ends with it.
  // ------------------------------------------------------------------

  function createVoice() {
    var audio = null;
    var purr = null; // while she purrs: { source, gain }, both empty until the sound is read
    var closing = 0;
    var lastMeow = 0;

    function open() {
      clearTimeout(closing);
      if (!audio) audio = new AudioContext();
      if (audio.state === "suspended") audio.resume();
      return audio;
    }

    function close() {
      clearTimeout(closing);
      if (audio) audio.close();
      audio = purr = null;
    }

    // `then` gets the sound, unless her voice was closed meanwhile.
    function read(name, then) {
      var a = open();
      fetch("/assets/" + name + ".wav")
        .then(function (answer) { return answer.arrayBuffer(); })
        .then(function (bytes) { return a.decodeAudioData(bytes); })
        .then(function (sound) { if (audio === a) then(a, sound); })
        .catch(function (error) { console.warn("The cat has no voice:", error); });
    }

    function player(a, sound, level) {
      var source = a.createBufferSource();
      var gain = a.createGain();
      source.buffer = sound;
      gain.gain.value = level;
      source.connect(gain);
      gain.connect(a.destination);
      return { source: source, gain: gain.gain };
    }

    function meow() {
      var now = performance.now();
      if (now - lastMeow < 900) return;
      lastMeow = now;
      read("meow", function (a, sound) {
        var p = player(a, sound, 0.7);
        p.source.playbackRate.value = 0.96 + Math.random() * 0.12;
        p.source.start();
      });
    }

    function startPurr() {
      if (purr) return;
      var mine = purr = { source: null, gain: null };
      read("purr", function (a, sound) {
        if (purr !== mine) return;
        var p = player(a, sound, 0.0001);
        var t = a.currentTime;
        p.source.loop = true;
        p.gain.setValueAtTime(0.0001, t + 0.3);
        p.gain.exponentialRampToValueAtTime(1, t + 0.8);
        p.source.start();
        mine.source = p.source;
        mine.gain = p.gain;
      });
    }

    function stopPurr() {
      if (!purr) return;
      if (purr.source) {
        var t = audio.currentTime;
        purr.gain.cancelScheduledValues(t);
        purr.gain.setValueAtTime(Math.max(0.0001, purr.gain.value), t);
        purr.gain.exponentialRampToValueAtTime(0.0001, t + 0.8);
        purr.source.stop(t + 0.85);
      }
      purr = null;
      closing = setTimeout(close, 1800);
    }

    return { meow: meow, startPurr: startPurr, stopPurr: stopPurr, close: close };
  }

  // ------------------------------------------------------------------
  // On the New Tab page
  // ------------------------------------------------------------------

  // `face`: her canvas. `root`: the page.
  function create(root, face) {
    var voice = createVoice();
    var active = false;
    var night = false;
    var sound = true;
    var mode = "awake"; // awake, petted, yawn, asleep
    var look = [0, 0];
    var since = 0;
    var until = 0;
    var liveUntil = 0;
    var lovedUntil = 0;
    var blinkAt = 0;
    var nextHeart = 0;
    var holding = false;
    var hearts = [];
    var frame = 0;
    var timer = 0;
    var drawn = "";

    // Less motion, asked for by the person or by Energy Saver: she stays still between two poses.
    function calm() {
      var d = document.documentElement.dataset;
      return d.motion === "reduced" || d.energySaver === "true";
    }

    function draw(now) {
      var still = calm();
      var t = now - since;
      var s = beads();
      var o = { eyes: "open", look: look, mouth: "", dy: !still && Math.sin(now / 700) > 0.3 ? 1 : 0 };
      if (mode === "asleep") {
        o.lying = true;
        o.eyes = "shut";
        o.dy = !still && Math.sin(now / 620) > 0 ? 1 : 0;
      } else if (mode === "petted") {
        o.eyes = "happy";
        o.mouth = t < 520 ? "meow" : "smile";
        o.blush = true;
        o.dy = 1;
      } else if (mode === "yawn") {
        o.eyes = "happy";
        o.mouth = "yawn";
        o.dy = 0;
      } else {
        o.wide = o.blush = now < lovedUntil;
        if (now > blinkAt + 130) blinkAt = now + 2200 + Math.random() * 3200;
        if (!still && now > blinkAt) o.eyes = "shut";
      }
      drawCat(s, o);
      if (mode === "petted") stamp(s, HAND, 20 + (still ? 0 : Math.round(Math.sin(t / 210) * 3)), 8, GLOVE);
      if (mode === "asleep") {
        for (var k = 0; k < 3; k++) {
          var p = ((still ? 0 : now / 2600) + k / 3) % 1;
          stamp(s, ZS[p > 0.45 ? 1 : 0], Math.round(36 + p * 6), Math.round(18 - p * 16), { z: night ? "#9fd2ff" : "#4f8fd6" });
        }
      }
      hearts = hearts.filter(function (h) { return now - h.at < 1500; });
      hearts.forEach(function (h) {
        var q = (now - h.at) / 1500;
        stamp(s, HEARTS[q > 0.75 || h.small ? 0 : 1], Math.round(h.x + Math.sin(q * 7 + h.x)), Math.round(h.y - q * 13), { r: h.color, l: "#ffe0e6" });
      });
      var key = s.join();
      if (key === drawn) return;
      drawn = key;
      show(face, s);
    }

    function be(next, ms) {
      mode = next;
      since = performance.now();
      until = ms ? since + ms : 0;
      wake();
    }

    function step(now) {
      if (mode === "petted") {
        if (holding) until = Math.max(until, now + 900);
        if (now > nextHeart && !calm()) {
          hearts.push({ x: Math.random() < 0.5 ? Math.random() * 3 : 39 + Math.random() * 3, y: 14 + Math.random() * 8, at: now, small: Math.random() < 0.4, color: ["#ff6f91", "#ff8fab", "#f9557f"][Math.floor(Math.random() * 3)] });
          nextHeart = now + 260;
        }
      }
      if (!until || now < until) return;
      if (mode === "petted") {
        voice.stopPurr();
        lovedUntil = now + 1800;
        be("awake");
      } else if (mode === "yawn") be("asleep", 6000);
      else if (mode === "asleep") be("awake");
    }

    // About 14 pictures a second while something moves, none a while after the pointer rests.
    function tick() {
      timer = 0;
      frame = requestAnimationFrame(function () {
        frame = 0;
        if (!active) return;
        var now = performance.now();
        step(now);
        draw(now);
        if (until || hearts.length || now < lovedUntil || (now < liveUntil && !calm())) again();
      });
    }

    function again() {
      if (!timer && !frame) timer = setTimeout(tick, 60);
    }

    function wake() {
      if (!active) return;
      liveUntil = performance.now() + 8000;
      again();
    }

    function onHead(e) {
      if (e.target.closest("a, button, input, textarea, #ntp-drawer")) return false;
      var her = face.getBoundingClientRect();
      var x = (e.clientX - her.left) / her.width * N;
      var y = (e.clientY - her.top) / her.height * N;
      return Math.hypot((x - 26) / 13, (y - (mode === "asleep" ? 26 : 21)) / 12) <= 1;
    }

    // A click on her head pets her, and goes on while the button is held.
    function onDown(e) {
      if (e.button !== 0 || !onHead(e)) return;
      holding = true;
      if (mode === "petted") {
        until = performance.now() + 3400;
        return;
      }
      if (sound) {
        voice.meow();
        voice.startPurr();
      }
      nextHeart = 0;
      be("petted", 4000);
    }

    function onUp() { holding = false; }

    return {
      // Again after every change of the page.
      show: function (next) {
        night = next.night;
        sound = next.sound;
        if (!sound) voice.close();
        drawn = "";
        if (!active) {
          active = true;
          mode = "awake";
          until = lovedUntil = 0;
          look = [0, 0];
          root.addEventListener("pointerdown", onDown, true);
          window.addEventListener("pointerup", onUp);
          window.addEventListener("pointercancel", onUp);
        }
        draw(performance.now());
      },
      pointer: function (x, y) {
        var her = face.getBoundingClientRect();
        var dx = x - (her.left + her.width * 0.6);
        var dy = y - (her.top + her.height * 0.52);
        var away = Math.hypot(dx, dy) || 1;
        var turn = Math.min(1, away / (her.width * 0.25));
        look = [dx / away * turn, dy / away * turn];
        if (calm()) draw(performance.now());
        else wake();
      },
      sleep: function () {
        voice.stopPurr();
        holding = false;
        if (mode !== "asleep") be("yawn", 260);
        else until = performance.now() + 6000;
      },
      hide: function () {
        if (!active) return;
        active = false;
        holding = false;
        clearTimeout(timer);
        cancelAnimationFrame(frame);
        timer = frame = 0;
        hearts = [];
        drawn = "";
        voice.close();
        root.removeEventListener("pointerdown", onDown, true);
        window.removeEventListener("pointerup", onUp);
        window.removeEventListener("pointercancel", onUp);
      },
    };
  }

  window.mbSiamese = {
    create: create,
    drawBackdrop: drawBackdrop,
    // Her picture alone, for the preview in Settings.
    paint: function (canvas) {
      var s = beads();
      canvas.width = canvas.height = N;
      drawCat(s, { eyes: "open", look: [0, 0], mouth: "", dy: 0 });
      show(canvas, s);
    },
  };
})();
