// Runs in the page when the person asks for the reading view or a note, after `Readability` and
// inside the same function (src/reader.rs). It works on a copy of the page and answers with texts
// and names of elements only: [unsaved, title, byline, language, direction, date, body, cut].
var LIMIT = 2500000;
var SKIP = /^(script|style|noscript|template|iframe|frame|object|embed|button|input|select|textarea|svg|canvas|video|audio|link|meta)$/;
var left = LIMIT;
var cut = false;

function clean(text) {
  return typeof text.toWellFormed === "function" ? text.toWellFormed() : text;
}

function take(text) {
  if (text.length > left) {
    text = text.slice(0, left);
    cut = true;
  }
  left -= text.length;
  return clean(text);
}

// How the formula was written, or else its letters.
function formula(e) {
  var tex = e.querySelector('annotation[encoding="application/x-tex"]');
  var math = e.localName === "math" ? e : e.querySelector("math");
  var img = e.querySelector("img[alt]");
  var wiki = "";
  try { wiki = JSON.parse((math || e).getAttribute("data-mw")).body.extsrc; } catch (_) {}
  var text = tex ? tex.textContent : (math && math.getAttribute("alttext")) || wiki || (img && img.alt) || e.textContent;
  return String(text).trim().replace(/^\{\\(?:display|text)style\s*([\s\S]*)\}$/, "$1");
}

function one(e, depth) {
  var tag = e.localName;
  if (SKIP.test(tag)) return null;
  left -= 8;
  if (tag === "x-math") return ["math", take(e.textContent)];
  if (tag === "img") {
    var small = function (name) { return e.hasAttribute(name) && parseInt(e.getAttribute(name), 10) < 24; };
    return small("width") || small("height") ? null : ["img", take(e.src || ""), take(e.alt || "")];
  }
  if (tag === "pre") return ["pre", take(e.textContent)];
  if (depth > 60) return take(e.textContent.replace(/\s+/g, " "));
  return [tag, tag === "a" ? take(e.href || "") : ""].concat(children(e, depth + 1));
}

function children(node, depth) {
  var out = [];
  for (var c = node.firstChild; c; c = c.nextSibling) {
    if (left <= 0) {
      cut = true;
      break;
    }
    if (c.nodeType === 3) {
      var text = take(c.data.replace(/\s+/g, " "));
      if (text) out.push(text);
    } else if (c.nodeType === 1) {
      var found = one(c, depth);
      if (found) out.push(found);
    }
  }
  return out;
}

function read(simple) {
  var copy = document.cloneNode(true);
  var drop = simple ? "noscript,.mw-editsection" : ".mw-editsection";
  copy.querySelectorAll(drop).forEach(function (e) { e.remove(); });
  // Readability drops formulas: the written one is often hidden, with a drawn twin after it.
  copy.querySelectorAll(".mwe-math-mathml-a11y, .mwe-math-element, .katex, math, mjx-container").forEach(function (e) {
    if (!copy.contains(e)) return;
    var before = e.previousElementSibling;
    if (e.localName === "mjx-container" && before && before.localName === "x-math") {
      e.remove();
      return;
    }
    var box = copy.createElement("x-math");
    box.textContent = formula(e);
    e.replaceWith(box);
  });
  return new Readability(copy, { keepClasses: true, serializer: function (e) { return e; } }).parse();
}

var found = null;
try {
  found = read(false);
} catch (_) {
  // A page can forbid writing HTML, which only the pictures inside <noscript> need.
  try { found = read(true); } catch (_) {}
}
var text = function (value) { return clean(String(value || "").slice(0, 1000)); };
found = found || {};
return JSON.stringify([
  UNSAVED, text(found.title), text(found.byline), text(found.lang), text(found.dir), text(found.publishedTime),
  found.content ? children(found.content, 0) : [], cut,
]);
