// Reading view. Rust sends the article as nested lists, [element, value, children...], and every
// element here is made from a name in MAKE. Nothing is ever read as HTML.
(function () {
  "use strict";

  var MB = window.MB;
  var $ = function (id) { return document.getElementById(id); };
  var root = document.documentElement;
  var article = null;
  var source = "";
  var view = { size: 19, width: "medium", tone: "auto", pictures: true };
  var CHOICES = { width: ["narrow", "medium", "wide"], tone: ["auto", "light", "sepia", "dark"] };
  var STEP = 2;

  function make(name) {
    return function () { return document.createElement(name); };
  }

  var MAKE = {
    a: function (value) {
      var link = document.createElement("a");
      if (/^https?:\/\//i.test(value)) link.href = value;
      return link;
    },
    pre: function (value) {
      var block = document.createElement("pre");
      block.textContent = value;
      return block;
    },
    math: function (value) {
      var text = document.createElement("code");
      text.className = "math";
      text.textContent = value;
      return text;
    },
  };
  ("p h2 h3 h4 ul ol li blockquote table tr th td hr br em strong code mark sub sup").split(" ")
    .forEach(function (name) { MAKE[name] = make(name); });

  function picture(value, alt) {
    var words = document.createElement("span");
    words.className = "reader-alt";
    words.textContent = alt;
    if (!view.pictures || !/^https:\/\//i.test(value)) return words;
    var img = document.createElement("img");
    img.referrerPolicy = "no-referrer";
    img.loading = "lazy";
    img.decoding = "async";
    img.alt = alt;
    img.addEventListener("error", function () { img.replaceWith(words); });
    img.src = value;
    return img;
  }

  function draw(node) {
    if (typeof node === "string") return document.createTextNode(node);
    if (node[0] === "img") return picture(node[1], node[2] || "");
    if (!Object.prototype.hasOwnProperty.call(MAKE, node[0])) return document.createTextNode("");
    var out = MAKE[node[0]](node[1]);
    for (var i = 2; i < node.length; i++) out.appendChild(draw(node[i]));
    if (node[0] !== "table") return out;
    var scroller = document.createElement("div");
    scroller.className = "reader-table";
    scroller.appendChild(out);
    return scroller;
  }

  function drawBody() {
    $("body").replaceChildren.apply($("body"), article ? article.body.map(draw) : []);
  }

  function applyView() {
    root.style.setProperty("--reader-size", view.size + "px");
    root.dataset.width = view.width;
    root.dataset.tone = view.tone;
    $("pictures").checked = view.pictures;
    Object.keys(CHOICES).forEach(function (name) {
      document.querySelectorAll('input[name="' + name + '"]').forEach(function (input) {
        input.checked = input.value === view[name];
      });
    });
  }

  function change(name, value) {
    if (view[name] === value) return;
    view[name] = value;
    applyView();
    if (name === "pictures") drawBody();
    MB.send({ cmd: "setReaderView", view: view });
  }

  function renderChoices() {
    Object.keys(CHOICES).forEach(function (name) {
      $(name).replaceChildren.apply($(name), CHOICES[name].map(function (value) {
        var label = document.createElement("label");
        var input = document.createElement("input");
        var text = document.createElement("span");
        input.type = "radio";
        input.name = name;
        input.value = value;
        input.addEventListener("change", function () { change(name, value); });
        text.textContent = MB.t("reader." + name + "s." + value);
        label.append(input, text);
        return label;
      }));
    });
  }

  function renderTexts() {
    MB.applyI18n();
    renderChoices();
    applyView();
    if (!article) {
      document.title = MB.t("reader.title");
      return;
    }
    document.title = article.title;
    $("from").textContent = article.site + " · " + MB.t("reader.minutes", { count: article.minutes });
  }

  function saved(folder) {
    $("status").textContent = MB.t("reader.saved", { folder: folder });
    $("show-note").hidden = false;
    $("save").disabled = true;
  }

  function show(msg) {
    article = msg.article;
    source = msg.source || "";
    if (msg.view) view = msg.view;
    $("bar").hidden = $("reader").hidden = !article;
    $("gone").hidden = !!article;
    $("gone-url").textContent = source;
    $("gone-open").hidden = !source;
    if (article) {
      $("title").textContent = article.title;
      $("byline").textContent = article.byline;
      $("byline").hidden = !article.byline;
      $("cut").hidden = !article.cut;
      $("reader").dir = article.rtl ? "rtl" : "auto";
      if (article.language) $("reader").lang = article.language;
      if (msg.saved) saved(msg.saved);
    }
    renderTexts();
    drawBody();
  }

  function openPanel(open) {
    $("panel").hidden = !open;
    $("display").setAttribute("aria-expanded", String(open));
  }

  function leave() {
    MB.send({ cmd: "readerAction", action: "leave" });
  }

  $("leave").addEventListener("click", leave);
  $("gone-open").addEventListener("click", leave);
  $("save").addEventListener("click", function () { MB.send({ cmd: "readerAction", action: "save" }); });
  $("show-note").addEventListener("click", function () { MB.send({ cmd: "readerAction", action: "showNote" }); });
  $("display").addEventListener("click", function () { openPanel($("panel").hidden); });
  $("smaller").addEventListener("click", function () { change("size", Math.max(15, view.size - STEP)); });
  $("larger").addEventListener("click", function () { change("size", Math.min(31, view.size + STEP)); });
  $("pictures").addEventListener("change", function () { change("pictures", $("pictures").checked); });
  $("panel").addEventListener("submit", function (e) { e.preventDefault(); });
  document.addEventListener("pointerdown", function (e) {
    if (!$("panel").hidden && !e.target.closest("#panel, #display")) openPanel(false);
  });
  document.addEventListener("keydown", function (e) {
    if (e.key !== "Escape" || $("panel").hidden) return;
    openPanel(false);
    $("display").focus();
  });

  window.mbOnLocaleChange = renderTexts;
  window.mbReceive = function (msg) {
    if (!msg) return;
    if (msg.type === "locale" && msg.strings) MB.setLocale(msg.strings, msg.meta || {});
    if (msg.type === "noteSaved") saved(msg.folder);
    if (msg.type === "noteFailed") $("status").textContent = MB.t("reader.failed");
    if (msg.appearance) MB.applyAppearance(msg.appearance);
    if (msg.type !== "state") return;
    show(msg);
  };

  MB.send({ cmd: "getState" });
})();
