// Clean New Tab page, drawn inside the chrome web view while the active tab
// is New Tab. Supports solid/ambient-gradient/custom-image backgrounds, optional
// minute-aligned clock, greeting, search box, drag-reorderable Quick Links,
// debounced local Quick Notes, and a customize drawer mounted on first use.
(function () {
  "use strict";

  var MB = window.MB;
  var $ = function (id) { return document.getElementById(id); };

  var ICON_PLUS = '<svg class="icon" viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9"/></svg>';
  var ICON_CLOSE = '<svg class="icon" viewBox="0 0 16 16" aria-hidden="true"><path d="m4.5 4.5 7 7m0-7-7 7"/></svg>';
  var ICON_PRIVATE = '<svg class="icon" viewBox="0 0 16 16" aria-hidden="true"><path d="M2 7.5h12M4.3 7.5 5.4 3.5h5.2l1.1 4M7.2 11.2h1.6"/><circle cx="5.2" cy="11.2" r="2"/><circle cx="10.8" cy="11.2" r="2"/></svg>';
  var MAX_WALLPAPER_BYTES = 8 * 1024 * 1024;

  var SCENES = ["auto", "none", "cream", "mint", "night", "siamese", "own1", "own2", "own3", "own4"];
  var MAX_RING = 8;

  var DEFAULT_PREFS = {
    scene: "auto",
    sceneMode: "auto",
    sceneLight: false,
    sceneSound: true,
    backgroundMode: "solid",
    gradientPreset: 0,
    hasWallpaper: false,
    imageDim: 45,
    showClock: false,
    clock24h: true,
    showGreeting: false,
    greetingText: "",
    showSearch: true,
    linksColumns: 4,
    linksShape: "rounded",
    showNotes: false,
    hideCustomizeButton: false,
  };

  var PRESETS = {
    minimal: { showClock: false, showGreeting: false, showSearch: true, showNotes: false, linksColumns: 4 },
    focus: { showClock: true, showGreeting: true, showSearch: true, showNotes: false, linksColumns: 4 },
    dashboard: { showClock: true, showGreeting: true, showSearch: true, showNotes: true, linksColumns: 6 },
  };

  var links = [];
  var prefs = Object.assign({}, DEFAULT_PREFS);
  var editing = false;
  // The tiles stay in place while the page is hidden; true when they must be
  // drawn again (first use, edit mode left behind, new language).
  var linksStale = true;
  var shown = false;
  var lastInfo = null;
  var lastPrivate = null;
  var lastWallpaperUrl = null;
  var lastNotes = "";
  var lastBgMode = null;
  var lastGradPreset = null;
  var lastDimVal = null;
  var lastGridCols = null;
  var lastShape = null;
  var clockTimer = null;
  var clockFormat = null;
  var clockFormatKey = "";
  var notesTimer = null;
  var notesDirty = false;
  var greetingTimer = null;
  var dimTimer = null;
  var dragIndex = -1;
  var scene = null; // the girl and her bookmarks, once shared/scene.js is here
  var sceneAsked = false;
  var searchTab = null; // the tab whose search the box shows

  // Always-present lightweight skeleton elements.
  var ntpEl = $("ntp");
  var innerEl = $("ntp-inner");
  var bgEl = $("ntp-bg");
  var clockEl = $("ntp-clock");
  var greetingEl = $("ntp-greeting");
  var wordmarkEl = $("wordmark");
  var wordmarkTextEl = $("wordmark-text");
  var wordmarkVersionEl = $("wordmark-version");
  var searchEl = $("ntp-search");
  var queryEl = $("ntp-query");
  var clearEl = $("ntp-clear");
  var kbdEl = $("ntp-kbd");
  var linksHeaderEl = $("links-header");
  var linksEl = $("links");
  var editLinksBtn = $("edit-links");
  var cornerZoneEl = $("ntp-corner-zone");
  var customizeBtn = $("ntp-customize-btn");

  // Lazily-mounted subtrees (zero initial DOM cost on startup).
  var linkFormEl = null;
  var linkTitleEl = null;
  var linkUrlEl = null;
  var notesCardEl = null;
  var notesEl = null;
  var privateEl = null;
  var drawerEl = null;
  var presetsEl = null;
  var gradientsBox = null;
  var imageControls = null;
  var wallpaperFileEl = null;
  var clearImageBtn = null;
  var imageDimEl = null;
  var dimValEl = null;
  var optClockEl = null;
  var clock24RowEl = null;
  var optClock24hEl = null;
  var optGreetingEl = null;
  var greetingInputEl = null;
  var optSearchEl = null;
  var optNotesEl = null;
  var optHideTriggerEl = null;
  var scenesBox = null;
  var charactersEl = null;
  var characters = null; // the last answer to listCharacters
  var sceneRowsEl = null;
  var updateBtn = null;
  var updateText = null;
  var updateAsked = false; // pressed since the panel opened: old results are not shown again
  var optLightEl = null;
  var colsSecEl = null;

  function syncBrand() {
    wordmarkTextEl.textContent = MB.meta.appName || "";
    var ver = MB.meta.displayVersion || MB.meta.version || "";
    wordmarkVersionEl.textContent = ver;
    wordmarkVersionEl.hidden = !ver;
    kbdEl.textContent = MB.isMac ? "\u2318K" : "Ctrl+K";
  }

  syncBrand();

  // The clear button takes the place of the shortcut hint while there is text.
  function syncSearchClear() {
    var empty = queryEl.value.length === 0;
    clearEl.hidden = empty;
    kbdEl.hidden = !empty;
  }

  function normalizePrefs(raw) {
    var p = Object.assign({}, DEFAULT_PREFS, raw && typeof raw === "object" ? raw : {});
    if (p.backgroundMode !== "solid" && p.backgroundMode !== "gradient" && p.backgroundMode !== "image") {
      p.backgroundMode = "solid";
    }
    if (SCENES.indexOf(p.scene) < 0 && !/^pack:/.test(p.scene)) p.scene = DEFAULT_PREFS.scene;
    if (p.sceneMode !== "day" && p.sceneMode !== "night") p.sceneMode = "auto";
    p.sceneLight = !!p.sceneLight;
    p.sceneSound = p.sceneSound !== false;
    var preset = Number(p.gradientPreset);
    p.gradientPreset = (preset >= 0 && preset <= 3) ? Math.round(preset) : 0;
    p.hasWallpaper = !!p.hasWallpaper;
    var dim = Number(p.imageDim);
    p.imageDim = Number.isFinite(dim) ? Math.max(0, Math.min(85, Math.round(dim))) : 45;
    p.showClock = !!p.showClock;
    p.clock24h = p.clock24h !== false;
    p.showGreeting = !!p.showGreeting;
    p.greetingText = typeof p.greetingText === "string" ? p.greetingText.slice(0, 60) : "";
    p.showSearch = p.showSearch !== false;
    var cols = Number(p.linksColumns);
    p.linksColumns = (cols === 4 || cols === 6 || cols === 8) ? cols : 4;
    if (p.linksShape !== "rounded" && p.linksShape !== "square" && p.linksShape !== "circle") {
      p.linksShape = "rounded";
    }
    p.showNotes = !!p.showNotes;
    p.hideCustomizeButton = !!p.hideCustomizeButton;
    return p;
  }

  function cleanPrefs(p) {
    return {
      scene: p.scene,
      sceneMode: p.sceneMode,
      sceneLight: !!p.sceneLight,
      sceneSound: !!p.sceneSound,
      backgroundMode: p.backgroundMode,
      gradientPreset: p.gradientPreset,
      hasWallpaper: !!p.hasWallpaper,
      imageDim: p.imageDim,
      showClock: !!p.showClock,
      clock24h: !!p.clock24h,
      showGreeting: !!p.showGreeting,
      greetingText: p.greetingText,
      showSearch: !!p.showSearch,
      linksColumns: p.linksColumns,
      linksShape: p.linksShape,
      showNotes: !!p.showNotes,
      hideCustomizeButton: !!p.hideCustomizeButton,
    };
  }

  function savePrefs(patch) {
    prefs = normalizePrefs(Object.assign({}, prefs, patch));
    applyPrefs(prefs, lastInfo ? lastInfo.wallpaperUrl : null, false);
    syncDrawer();
    MB.send({ cmd: "saveNewTabPrefs", prefs: cleanPrefs(prefs) });
  }

  // ------------------------------------------------------------------
  // Lazy DOM builders (mounted strictly on first demand)
  // ------------------------------------------------------------------

  function ensureLinkForm() {
    if (linkFormEl) return linkFormEl;
    var form = document.createElement("form");
    form.className = "link-form";
    form.id = "link-form";
    form.autocomplete = "off";
    form.hidden = true;
    form.innerHTML =
      '<input class="field" id="link-title" type="text" maxlength="40" data-i18n-placeholder="newtab.linkTitle">' +
      '<input class="field" id="link-url" type="text" spellcheck="false" data-i18n-placeholder="newtab.linkUrlPlaceholder">' +
      '<button class="ghost-btn" type="button" id="link-cancel" data-i18n="newtab.cancel"></button>' +
      '<button class="primary-btn" type="submit" data-i18n="newtab.save"></button>';
    linksEl.insertAdjacentElement("afterend", form);
    MB.applyI18n(form);

    linkFormEl = form;
    linkTitleEl = form.querySelector("#link-title");
    linkUrlEl = form.querySelector("#link-url");
    var cancelBtn = form.querySelector("#link-cancel");

    form.addEventListener("submit", function (e) {
      e.preventDefault();
      var url = linkUrlEl.value.trim();
      if (!looksLikeUrl(url)) {
        linkUrlEl.classList.add("invalid");
        linkUrlEl.title = MB.t("newtab.invalidUrl");
        linkUrlEl.focus();
        return;
      }
      links.push({ title: linkTitleEl.value.trim(), url: url });
      saveLinks();
      closeForm();
      renderLinks();
    });
    cancelBtn.addEventListener("click", closeForm);
    linkUrlEl.addEventListener("input", function () { linkUrlEl.classList.remove("invalid"); });
    return linkFormEl;
  }

  function ensureNotesCard() {
    if (notesCardEl) return notesCardEl;
    var card = document.createElement("section");
    card.className = "ntp-notes";
    card.id = "ntp-notes-card";
    card.hidden = true;
    card.innerHTML =
      '<label for="ntp-notes" data-i18n="newtab.notesTitle"></label>' +
      '<textarea id="ntp-notes" class="ntp-notes-input" rows="4" maxlength="16384" data-i18n-placeholder="newtab.notesPlaceholder"></textarea>';
    innerEl.appendChild(card);
    MB.applyI18n(card);

    notesCardEl = card;
    notesEl = card.querySelector("#ntp-notes");
    notesEl.value = lastNotes;

    notesEl.addEventListener("input", function () {
      if (lastPrivate) return;
      notesDirty = true;
      lastNotes = notesEl.value;
      if (notesTimer !== null) clearTimeout(notesTimer);
      notesTimer = setTimeout(function () {
        notesTimer = null;
        notesDirty = false;
        MB.send({ cmd: "saveNotes", text: notesEl.value });
      }, 400);
    });
    notesEl.addEventListener("blur", flushNotesSave);
    return notesCardEl;
  }

  function ensurePrivateCard() {
    if (privateEl) return privateEl;
    var sec = document.createElement("section");
    sec.className = "ntp-private";
    sec.id = "ntp-private";
    sec.hidden = true;
    sec.innerHTML =
      "<h2>" + ICON_PRIVATE + '<span data-i18n="newtab.privateTitle"></span></h2>' +
      '<p data-i18n="newtab.privateSubtitle"></p>' +
      '<div class="ntp-private-grid">' +
        '<div><h3 data-i18n="newtab.privateProtectsTitle"></h3><p data-i18n="newtab.privateProtectsList"></p></div>' +
        '<div><h3 data-i18n="newtab.privateLimitsTitle"></h3><p data-i18n="newtab.privateLimitsList"></p></div>' +
      "</div>" +
      '<p data-i18n="newtab.privateProtectionsActive"></p>';
    innerEl.appendChild(sec);
    MB.applyI18n(sec);
    privateEl = sec;
    return privateEl;
  }

  function ensureDrawer() {
    if (drawerEl) return drawerEl;
    var aside = document.createElement("aside");
    aside.id = "ntp-drawer";
    aside.className = "ntp-drawer mb-pop-enter";
    aside.hidden = true;
    aside.innerHTML =
      '<div class="ntp-drawer-head">' +
        '<h2 class="ntp-drawer-title" data-i18n="newtab.customize"></h2>' +
        '<button id="ntp-characters-back" type="button"><svg class="icon" viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5 5.500 8l4.500 4.500"/></svg><span data-i18n="newtab.charactersTitle"></span></button>' +
        '<button id="ntp-drawer-close" class="icon-btn" type="button" data-i18n-title="chrome.close">' + ICON_CLOSE + "</button>" +
      "</div>" +
      '<div id="ntp-characters" class="ntp-drawer-body" aria-live="polite"></div>' +
      '<div id="ntp-options" class="ntp-drawer-body">' +
        '<section class="ntp-drawer-sec">' +
          '<div class="ntp-drawer-label" id="ntp-presets-label" data-i18n="newtab.presetsLabel"></div>' +
          '<div id="ntp-presets" class="ntp-presets" role="group" aria-labelledby="ntp-presets-label">' +
            '<button type="button" class="drawer-btn" data-preset="minimal" data-i18n="newtab.presetMinimal"></button>' +
            '<button type="button" class="drawer-btn" data-preset="focus" data-i18n="newtab.presetFocus"></button>' +
            '<button type="button" class="drawer-btn" data-preset="dashboard" data-i18n="newtab.presetDashboard"></button>' +
          "</div>" +
        "</section>" +
        '<section class="ntp-drawer-sec">' +
          '<div class="ntp-drawer-label" id="ntp-scene-label" data-i18n="newtab.scene"></div>' +
          '<div id="ntp-scenes" class="ntp-presets" role="group" aria-labelledby="ntp-scene-label"></div>' +
          '<button id="ntp-get-characters" class="drawer-btn" type="button" data-i18n="newtab.getCharacters"></button>' +
          '<div id="ntp-scene-rows">' +
            '<div class="ntp-seg" role="radiogroup" data-i18n-title="newtab.sceneMode">' +
              '<label><input type="radio" name="ntp-scene-mode" value="auto"><span data-i18n="newtab.sceneAuto"></span></label>' +
              '<label><input type="radio" name="ntp-scene-mode" value="day"><span data-i18n="newtab.sceneDay"></span></label>' +
              '<label><input type="radio" name="ntp-scene-mode" value="night"><span data-i18n="newtab.sceneDark"></span></label>' +
            "</div>" +
            '<label class="ntp-toggle-row"><span data-i18n="newtab.sceneLight"></span><input id="ntp-opt-light" class="switch" type="checkbox"></label>' +
            '<label class="ntp-toggle-row" id="ntp-sound-row"><span data-i18n="newtab.sceneSound"></span><input id="ntp-opt-sound" class="switch" type="checkbox"></label>' +
            '<p class="ntp-drawer-note" id="ntp-cat-note" data-i18n="newtab.sceneSiameseHint"></p>' +
          "</div>" +
        "</section>" +
        '<section class="ntp-drawer-sec" id="ntp-update-sec">' +
          '<button type="button" class="drawer-btn" id="ntp-update"></button>' +
          '<div class="ntp-drawer-note" id="ntp-update-text" role="status" hidden></div>' +
        "</section>" +
        '<section class="ntp-drawer-sec">' +
          '<div class="ntp-drawer-label" id="ntp-bg-mode-label" data-i18n="newtab.background"></div>' +
          '<div class="ntp-seg" role="radiogroup" aria-labelledby="ntp-bg-mode-label">' +
            '<label><input type="radio" name="ntp-bg-mode" value="solid"><span data-i18n="newtab.bgSolid"></span></label>' +
            '<label><input type="radio" name="ntp-bg-mode" value="gradient"><span data-i18n="newtab.bgGradient"></span></label>' +
            '<label><input type="radio" name="ntp-bg-mode" value="image"><span data-i18n="newtab.bgImage"></span></label>' +
          "</div>" +
          '<div id="ntp-gradients" class="ntp-gradients" hidden>' +
            [0, 1, 2, 3].map(function (n) {
              return '<button type="button" class="ntp-grad-swatch" data-preset="' + n + '" aria-label="' + (n + 1) + '"></button>';
            }).join("") +
          "</div>" +
          '<div id="ntp-image-controls" class="ntp-image-controls" hidden>' +
            '<input id="ntp-wallpaper-file" type="file" accept="image/*" hidden>' +
            '<div class="ntp-image-actions">' +
              '<button id="ntp-choose-image" class="drawer-btn" type="button" data-i18n="newtab.chooseImage"></button>' +
              '<button id="ntp-clear-image" class="drawer-btn" type="button" data-i18n="newtab.clearImage" hidden></button>' +
            "</div>" +
            '<label class="ntp-range-row">' +
              '<span class="ntp-range-head"><span data-i18n="newtab.imageDim"></span><span id="ntp-dim-val"></span></span>' +
              '<input id="ntp-image-dim" type="range" min="0" max="85" step="5" value="45">' +
            "</label>" +
          "</div>" +
        "</section>" +
        '<section class="ntp-drawer-sec">' +
          '<label class="ntp-toggle-row"><span data-i18n="newtab.showClock"></span><input id="ntp-opt-clock" class="switch" type="checkbox"></label>' +
          '<label class="ntp-toggle-row" id="ntp-clock24-row"><span data-i18n="newtab.clock24h"></span><input id="ntp-opt-clock24h" class="switch" type="checkbox"></label>' +
          '<label class="ntp-toggle-row"><span data-i18n="newtab.showGreeting"></span><input id="ntp-opt-greeting" class="switch" type="checkbox"></label>' +
          '<input id="ntp-greeting-input" class="drawer-field" type="text" maxlength="60" data-i18n-placeholder="newtab.greetingPlaceholder" hidden>' +
          '<label class="ntp-toggle-row"><span data-i18n="newtab.showSearch"></span><input id="ntp-opt-search" class="switch" type="checkbox"></label>' +
          '<label class="ntp-toggle-row"><span data-i18n="newtab.showNotes"></span><input id="ntp-opt-notes" class="switch" type="checkbox"></label>' +
        "</section>" +
        '<section class="ntp-drawer-sec" id="ntp-cols-sec">' +
          '<div class="ntp-drawer-label" id="ntp-cols-label" data-i18n="newtab.linksColumns"></div>' +
          '<div class="ntp-seg" role="radiogroup" aria-labelledby="ntp-cols-label">' +
            '<label><input type="radio" name="ntp-cols" value="4"><span>4</span></label>' +
            '<label><input type="radio" name="ntp-cols" value="6"><span>6</span></label>' +
            '<label><input type="radio" name="ntp-cols" value="8"><span>8</span></label>' +
          "</div>" +
        "</section>" +
        '<section class="ntp-drawer-sec">' +
          '<div class="ntp-drawer-label" id="ntp-shape-label" data-i18n="newtab.linksShape"></div>' +
          '<div class="ntp-seg" role="radiogroup" aria-labelledby="ntp-shape-label">' +
            '<label><input type="radio" name="ntp-shape" value="rounded"><span data-i18n="newtab.shapeRounded"></span></label>' +
            '<label><input type="radio" name="ntp-shape" value="square"><span data-i18n="newtab.shapeSquare"></span></label>' +
            '<label><input type="radio" name="ntp-shape" value="circle"><span data-i18n="newtab.shapeCircle"></span></label>' +
          "</div>" +
        "</section>" +
        '<label class="ntp-toggle-row">' +
          '<span><span data-i18n="newtab.customizeTriggerHide"></span>' +
          '<span class="ntp-toggle-hint" data-i18n="newtab.customizeTriggerHideHint"></span></span>' +
          '<input id="ntp-opt-hide-trigger" class="switch" type="checkbox">' +
        "</label>" +
      "</div>" +
      '<div class="ntp-drawer-foot">' +
        '<button id="ntp-open-settings" class="drawer-btn" type="button" data-i18n="newtab.openAppearance"></button>' +
      "</div>";

    ntpEl.appendChild(aside);
    MB.applyI18n(aside);
    MB.initRanges(aside);

    drawerEl = aside;
    presetsEl = aside.querySelector("#ntp-presets");
    gradientsBox = aside.querySelector("#ntp-gradients");
    imageControls = aside.querySelector("#ntp-image-controls");
    wallpaperFileEl = aside.querySelector("#ntp-wallpaper-file");
    clearImageBtn = aside.querySelector("#ntp-clear-image");
    imageDimEl = aside.querySelector("#ntp-image-dim");
    dimValEl = aside.querySelector("#ntp-dim-val");
    optClockEl = aside.querySelector("#ntp-opt-clock");
    clock24RowEl = aside.querySelector("#ntp-clock24-row");
    optClock24hEl = aside.querySelector("#ntp-opt-clock24h");
    optGreetingEl = aside.querySelector("#ntp-opt-greeting");
    greetingInputEl = aside.querySelector("#ntp-greeting-input");
    optSearchEl = aside.querySelector("#ntp-opt-search");
    optNotesEl = aside.querySelector("#ntp-opt-notes");
    optHideTriggerEl = aside.querySelector("#ntp-opt-hide-trigger");
    scenesBox = aside.querySelector("#ntp-scenes");
    sceneRowsEl = aside.querySelector("#ntp-scene-rows");
    updateBtn = aside.querySelector("#ntp-update");
    updateText = aside.querySelector("#ntp-update-text");
    updateBtn.addEventListener("click", function () {
      updateAsked = true;
      MB.send({ cmd: "getUpdates" });
    });
    optLightEl = aside.querySelector("#ntp-opt-light");
    colsSecEl = aside.querySelector("#ntp-cols-sec");

    aside.querySelector("#ntp-drawer-close").addEventListener("click", closeDrawer);
    charactersEl = aside.querySelector("#ntp-characters");
    aside.querySelector("#ntp-get-characters").addEventListener("click", function () {
      aside.classList.add("choosing");
      renderCharacters({ loading: true, items: [] });
      aside.querySelector("#ntp-characters-back").focus();
      MB.send({ cmd: "listCharacters" });
    });
    aside.querySelector("#ntp-characters-back").addEventListener("click", function () {
      aside.classList.remove("choosing");
      aside.querySelector("#ntp-get-characters").focus();
    });
    charactersEl.addEventListener("click", function (e) {
      var btn = e.target.closest("button[data-do]");
      if (!btn) return;
      if (btn.dataset.do === "list") MB.send({ cmd: "listCharacters" });
      else if (btn.dataset.do === "use") savePrefs({ scene: btn.dataset.scene });
      else MB.send({ cmd: btn.dataset.do === "get" ? "getCharacter" : "removeCharacter", id: btn.dataset.id });
    });

    presetsEl.addEventListener("click", function (e) {
      var btn = e.target.closest(".drawer-btn");
      if (!btn) return;
      var spec = PRESETS[btn.dataset.preset];
      if (spec) savePrefs(spec);
    });

    scenesBox.addEventListener("click", function (e) {
      var btn = e.target.closest(".drawer-btn");
      if (btn) savePrefs({ scene: btn.dataset.scene });
    });
    aside.querySelectorAll('input[name="ntp-scene-mode"]').forEach(function (radio) {
      radio.addEventListener("change", function () {
        if (radio.checked) savePrefs({ sceneMode: radio.value });
      });
    });
    optLightEl.addEventListener("change", function () {
      savePrefs({ sceneLight: optLightEl.checked });
    });
    aside.querySelector("#ntp-opt-sound").addEventListener("change", function (e) {
      savePrefs({ sceneSound: e.target.checked });
    });

    aside.querySelectorAll('input[name="ntp-bg-mode"]').forEach(function (radio) {
      radio.addEventListener("change", function () {
        if (radio.checked) savePrefs({ backgroundMode: radio.value });
      });
    });

    gradientsBox.addEventListener("click", function (e) {
      var btn = e.target.closest(".ntp-grad-swatch");
      if (!btn) return;
      savePrefs({ backgroundMode: "gradient", gradientPreset: Number(btn.dataset.preset) || 0 });
    });

    aside.querySelector("#ntp-choose-image").addEventListener("click", function () {
      wallpaperFileEl.click();
    });

    wallpaperFileEl.addEventListener("change", function () {
      var file = wallpaperFileEl.files && wallpaperFileEl.files[0];
      wallpaperFileEl.value = "";
      if (!file || !/^image\//.test(file.type) || file.size > MAX_WALLPAPER_BYTES) return;
      var reader = new FileReader();
      reader.onload = function () {
        if (typeof reader.result === "string") {
          MB.send({ cmd: "setNewTabWallpaper", dataUrl: reader.result });
        }
      };
      reader.readAsDataURL(file);
    });

    clearImageBtn.addEventListener("click", function () {
      MB.send({ cmd: "clearNewTabWallpaper" });
    });

    imageDimEl.addEventListener("input", function () {
      var v = Math.max(0, Math.min(85, Math.round(Number(imageDimEl.value) || 0)));
      prefs.imageDim = v;
      MB.syncRange(imageDimEl);
      dimValEl.textContent = MB.percent(v);
      if (!lastPrivate && prefs.backgroundMode === "image" && lastInfo && lastInfo.wallpaperUrl) {
        var dimStr = String(v / 100);
        if (lastDimVal !== dimStr) {
          lastDimVal = dimStr;
          ntpEl.style.setProperty("--ntp-dim", dimStr);
        }
      }
      clearTimeout(dimTimer);
      dimTimer = setTimeout(function () {
        MB.send({ cmd: "saveNewTabPrefs", prefs: cleanPrefs(prefs) });
      }, 180);
    });

    optClockEl.addEventListener("change", function () {
      savePrefs({ showClock: optClockEl.checked });
    });
    optClock24hEl.addEventListener("change", function () {
      savePrefs({ clock24h: optClock24hEl.checked });
    });
    optGreetingEl.addEventListener("change", function () {
      savePrefs({ showGreeting: optGreetingEl.checked });
    });

    greetingInputEl.addEventListener("input", function () {
      prefs.greetingText = greetingInputEl.value.slice(0, 60);
      renderGreeting(prefs, false);
      clearTimeout(greetingTimer);
      greetingTimer = setTimeout(function () {
        MB.send({ cmd: "saveNewTabPrefs", prefs: cleanPrefs(prefs) });
      }, 220);
    });

    optSearchEl.addEventListener("change", function () {
      savePrefs({ showSearch: optSearchEl.checked });
    });
    optNotesEl.addEventListener("change", function () {
      savePrefs({ showNotes: optNotesEl.checked });
    });
    optHideTriggerEl.addEventListener("change", function () {
      savePrefs({ hideCustomizeButton: optHideTriggerEl.checked });
    });

    aside.querySelectorAll('input[name="ntp-cols"]').forEach(function (radio) {
      radio.addEventListener("change", function () {
        if (radio.checked) savePrefs({ linksColumns: Number(radio.value) });
      });
    });

    aside.querySelectorAll('input[name="ntp-shape"]').forEach(function (radio) {
      radio.addEventListener("change", function () {
        if (radio.checked) savePrefs({ linksShape: radio.value });
      });
    });

    aside.querySelector("#ntp-open-settings").addEventListener("click", function () {
      closeDrawer();
      MB.send({ cmd: "openSettings" });
    });

    return drawerEl;
  }

  // ------------------------------------------------------------------
  // Clock & greeting (runs strictly while visible && enabled, aligned to minute)
  // ------------------------------------------------------------------

  function stopClock() {
    if (clockTimer !== null) {
      clearTimeout(clockTimer);
      clockTimer = null;
    }
  }

  function formatTime(date, use24h) {
    var key = (MB.meta.language || "") + use24h;
    if (clockFormatKey !== key) {
      clockFormatKey = key;
      clockFormat = new Intl.DateTimeFormat(MB.meta.language || undefined, {
        hour: use24h ? "2-digit" : "numeric",
        minute: "2-digit",
        hourCycle: use24h ? "h23" : "h12",
      });
    }
    return clockFormat.format(date);
  }

  function renderGreeting(p, isPrivate, now) {
    var show = !isPrivate && !!p.showGreeting;
    greetingEl.hidden = !show;
    if (!show) return;
    var h = (now || new Date()).getHours();
    var key = h < 12 ? "newtab.greetingMorning" : h < 18 ? "newtab.greetingAfternoon" : "newtab.greetingEvening";
    var base = MB.t(key);
    var custom = p.greetingText.trim();
    var nextText = custom ? base + ", " + custom : base;
    if (greetingEl.textContent !== nextText) greetingEl.textContent = nextText;
  }

  function renderClockTick() {
    var now = new Date();
    var timeText = formatTime(now, prefs.clock24h);
    if (clockEl.textContent !== timeText) clockEl.textContent = timeText;
    if (prefs.showGreeting) renderGreeting(prefs, false, now);
  }

  function scheduleClock() {
    clockTimer = setTimeout(function () {
      renderClockTick();
      scheduleClock();
    }, 60000 - (Date.now() % 60000) + 20);
  }

  function syncClock(p, isPrivate) {
    var show = shown && !isPrivate && p.showClock;
    clockEl.hidden = !show;
    if (!show) {
      stopClock();
      return;
    }
    renderClockTick();
    if (clockTimer === null) scheduleClock();
  }

  // ------------------------------------------------------------------
  // Background, grid layout & appearance prefs
  // ------------------------------------------------------------------

  // Four links and the "add" tile share one row of five.
  function syncGridLayout() {
    var totalTiles = links.length + (links.length < 12 ? 1 : 0);
    var cols = prefs.linksColumns === 4 && totalTiles === 5 ? 5 : prefs.linksColumns;
    if (lastGridCols === cols) return;
    lastGridCols = cols;
    ntpEl.dataset.cols = String(cols);
  }

  function applyBackground(p, wallpaperUrl, isPrivate) {
    var mode = isPrivate ? "solid" : p.backgroundMode;
    var hasImg = !isPrivate && mode === "image" && !!wallpaperUrl;
    var effectiveMode = (mode === "image" && !hasImg) ? "solid" : mode;
    if (lastBgMode !== effectiveMode) {
      lastBgMode = effectiveMode;
      ntpEl.dataset.bg = effectiveMode;
    }
    var gradStr = String(p.gradientPreset);
    if (lastGradPreset !== gradStr) {
      lastGradPreset = gradStr;
      ntpEl.dataset.grad = gradStr;
    }

    if (hasImg) {
      if (lastWallpaperUrl !== wallpaperUrl) {
        lastWallpaperUrl = wallpaperUrl;
        bgEl.style.backgroundImage = 'url("' + String(wallpaperUrl).replace(/["\\]/g, "\\$&") + '")';
      }
      var dimStr = String(p.imageDim / 100);
      if (lastDimVal !== dimStr) {
        lastDimVal = dimStr;
        ntpEl.style.setProperty("--ntp-dim", dimStr);
      }
    } else {
      if (lastWallpaperUrl !== null) {
        lastWallpaperUrl = null;
        bgEl.style.backgroundImage = "";
      }
      if (lastDimVal !== "0") {
        lastDimVal = "0";
        ntpEl.style.setProperty("--ntp-dim", "0");
      }
    }
  }

  function applyPrefs(p, wallpaperUrl, isPrivate) {
    applyBackground(p, wallpaperUrl, isPrivate);
    syncClock(p, isPrivate);
    renderGreeting(p, isPrivate);
    wordmarkEl.hidden = !isPrivate && (p.showClock || p.showGreeting || p.scene !== "none");
    searchEl.hidden = !isPrivate && !p.showSearch;
    syncGridLayout();
    if (lastShape !== p.linksShape) {
      lastShape = p.linksShape;
      ntpEl.dataset.shape = p.linksShape;
    }
    var showNotes = !isPrivate && !!p.showNotes;
    if (showNotes) {
      ensureNotesCard();
      notesCardEl.hidden = false;
    } else if (notesCardEl) {
      notesCardEl.hidden = true;
    }
    cornerZoneEl.hidden = isPrivate || !!p.hideCustomizeButton;
    syncScene(p, isPrivate);
  }

  // ------------------------------------------------------------------
  // The girl in the middle (shared/scene.js, loaded when she is first shown)
  // ------------------------------------------------------------------

  function ownLooks() {
    return lastInfo && Array.isArray(lastInfo.looks) ? lastInfo.looks : [];
  }

  // Nobody chosen, or a picture that is gone: the first picture, else Cream.
  function sceneOf(p) {
    var own = ownLooks();
    if (p.scene !== "auto" && !/^(own|pack:)/.test(p.scene)) return p.scene;
    if (own.some(function (l) { return l.id === p.scene; })) return p.scene;
    return own.length ? own[0].id : "cream";
  }

  // The first bookmarks, then quick links to other sites while there are too few.
  function ringLinks() {
    var marks = lastInfo.bookmarks || [];
    function site(l) { return MB.hostOf(l.url).replace(/^([a-z]{2}|www)\.(?=.+\.)/, ""); }
    var known = marks.map(site);
    var icons = {};
    var others = (lastInfo.quickLinks || []).filter(function (l) {
      icons[site(l)] = l.favicon;
      return known.indexOf(site(l)) < 0;
    });
    return marks.concat(others).slice(0, MAX_RING).map(function (l) {
      return { title: l.title || MB.hostOf(l.url) || l.url, url: l.url, favicon: l.favicon || icons[site(l)] };
    });
  }

  function openFromRing(link, inBackground) {
    MB.send(inBackground ? { cmd: "newTab", url: link.url } : { cmd: "navigate", input: link.url });
  }

  function syncScene(p, isPrivate) {
    var on = shown && !isPrivate && p.scene !== "none";
    linksHeaderEl.hidden = linksEl.hidden = isPrivate || on;
    if (!on) {
      if (scene) scene.hide();
      return;
    }
    closeForm();
    if (!window.mbScene) {
      if (sceneAsked) return;
      sceneAsked = true;
      var script = document.createElement("script");
      script.src = "/shared/scene.js";
      script.addEventListener("load", function () {
        if (shown) syncScene(prefs, !!lastPrivate);
      });
      document.body.appendChild(script);
      return;
    }
    if (!scene) scene = window.mbScene.create(ntpEl, searchEl, { icon: monoEl, open: openFromRing });
    var name = sceneOf(p);
    var dark = getComputedStyle(document.documentElement).colorScheme === "dark";
    // What stands above and under the ring takes its room.
    ntpEl.style.setProperty("--scene-extra", (p.showClock ? 56 : 0) + (p.showGreeting ? 36 : 0) - (p.showSearch ? 0 : 64) + "px");
    scene.show({
      scene: name,
      own: ownLooks().filter(function (l) { return l.id === name; })[0] || null,
      night: p.sceneMode === "night" || (p.sceneMode === "auto" && dark),
      light: p.sceneLight,
      sound: p.sceneSound,
      backdrop: ntpEl.dataset.bg === "solid",
      links: ringLinks(),
    });
  }

  // ------------------------------------------------------------------
  // Quick Links (+ drag-and-drop reorder)
  // ------------------------------------------------------------------

  function monoEl(link) {
    var mono = document.createElement("span");
    mono.className = "mono";
    var own = /\/ql\/([a-z]+)\.svg$/.exec(link.favicon || "");
    if (own) {
      mono.innerHTML = '<svg class="mark ' + own[1] + '" aria-hidden="true"><use href="#ql-' + own[1] + '"/></svg>';
      return mono;
    }
    var letter = document.createElement("span");
    letter.className = "mono-letter";
    letter.textContent = MB.monogram(link.title, link.url);
    mono.appendChild(letter);
    mono.style.setProperty("--hue", String(MB.hueFor(MB.hostOf(link.url) || link.title)));
    if (link.favicon) {
      var img = document.createElement("img");
      img.alt = "";
      img.decoding = "async";
      img.loading = "lazy";
      img.addEventListener("load", function () { mono.classList.add("img-ok"); });
      img.addEventListener("error", function () { img.remove(); });
      img.src = link.favicon;
      mono.appendChild(img);
    }
    return mono;
  }

  function renderLinks() {
    syncGridLayout();
    var frag = document.createDocumentFragment();
    links.forEach(function (link, index) {
      var a = document.createElement("a");
      a.className = "link";
      a.href = link.url;
      a.title = link.url;
      a.draggable = true;
      var name = document.createElement("span");
      name.className = "name";
      name.textContent = link.title;
      a.appendChild(monoEl(link));
      a.appendChild(name);
      if (editing) {
        var remove = document.createElement("button");
        remove.className = "remove";
        remove.type = "button";
        remove.innerHTML = ICON_CLOSE;
        remove.title = MB.t("newtab.remove");
        remove.setAttribute("aria-label", MB.t("newtab.remove"));
        remove.addEventListener("click", function (e) {
          e.preventDefault();
          e.stopPropagation();
          links.splice(index, 1);
          saveLinks();
          renderLinks();
        });
        a.appendChild(remove);
      }
      a.addEventListener("dragstart", function (e) {
        dragIndex = index;
        a.classList.add("dragging");
        if (e.dataTransfer) {
          e.dataTransfer.effectAllowed = "move";
          e.dataTransfer.setData("text/plain", String(index));
        }
      });
      a.addEventListener("dragover", function (e) {
        if (dragIndex < 0 || dragIndex === index) return;
        e.preventDefault();
        if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
        a.classList.add("drag-over");
      });
      a.addEventListener("dragleave", function () {
        a.classList.remove("drag-over");
      });
      a.addEventListener("drop", function (e) {
        if (dragIndex < 0) return;
        e.preventDefault();
        a.classList.remove("drag-over");
        var from = dragIndex;
        dragIndex = -1;
        if (from === index || from >= links.length) return;
        var moved = links.splice(from, 1)[0];
        links.splice(index, 0, moved);
        saveLinks();
        renderLinks();
      });
      a.addEventListener("dragend", function () {
        dragIndex = -1;
        linksEl.querySelectorAll(".dragging, .drag-over").forEach(function (node) {
          node.classList.remove("dragging", "drag-over");
        });
      });
      a.addEventListener("click", function (e) {
        e.preventDefault();
        if (editing) return;
        MB.send({ cmd: "navigate", input: link.url });
      });
      a.addEventListener("auxclick", function (e) {
        if (e.button !== 1 || editing) return;
        e.preventDefault();
        MB.send({ cmd: "newTab", url: link.url });
      });
      frag.appendChild(a);
    });
    if (links.length < 12) {
      var add = document.createElement("button");
      add.type = "button";
      add.className = "link add";
      add.innerHTML = '<span class="mono">' + ICON_PLUS + '</span><span class="name"></span>';
      add.querySelector(".name").textContent = MB.t("newtab.addLink");
      add.addEventListener("click", openForm);
      frag.appendChild(add);
    }
    linksEl.replaceChildren(frag);
    linksStale = false;
    var editLabel = MB.t(editing ? "newtab.done" : "newtab.edit");
    if (editLinksBtn.textContent !== editLabel) editLinksBtn.textContent = editLabel;
    editLinksBtn.hidden = links.length === 0 && !editing;
  }

  function saveLinks() {
    MB.send({
      cmd: "saveQuickLinks",
      links: links.map(function (l) { return { title: l.title, url: l.url }; }),
    });
  }

  function openForm() {
    ensureLinkForm();
    linkFormEl.hidden = false;
    linkTitleEl.value = "";
    linkUrlEl.value = "";
    linkUrlEl.classList.remove("invalid");
    linkTitleEl.focus();
  }

  function closeForm() {
    if (linkFormEl) linkFormEl.hidden = true;
  }

  function looksLikeUrl(text) {
    return /^(https?:\/\/)?[^\s/?#]+\.[^\s/?#]{2,}([/?#]\S*)?$/i.test(text) || /^(https?:\/\/)?localhost(:\d+)?/i.test(text);
  }

  editLinksBtn.addEventListener("click", function () {
    editing = !editing;
    renderLinks();
  });

  // Search box interactions (submit, live clear button, interactive Ctrl+K/Cmd+K keycap).
  function setSearch(text) {
    queryEl.value = text;
    syncSearchClear();
  }

  function clearSearch() {
    setSearch("");
    MB.sendDraft(searchTab, "search", null);
  }

  queryEl.addEventListener("input", function () {
    syncSearchClear();
    MB.sendDraft(searchTab, "search", queryEl.value || null);
  });

  queryEl.addEventListener("keydown", function (e) {
    if (e.key !== "Escape" || !queryEl.value) return;
    e.preventDefault();
    e.stopPropagation();
    clearSearch();
  });

  clearEl.addEventListener("click", function () {
    clearSearch();
    queryEl.focus();
  });

  kbdEl.addEventListener("click", function () { queryEl.focus(); });

  searchEl.addEventListener("submit", function (e) {
    e.preventDefault();
    var q = queryEl.value.trim();
    if (!q) return;
    clearSearch();
    MB.send({ cmd: "navigate", input: q });
  });

  // ------------------------------------------------------------------
  // Quick Notes (local plain text, debounced 400ms)
  // ------------------------------------------------------------------

  function flushNotesSave() {
    if (notesTimer !== null) {
      clearTimeout(notesTimer);
      notesTimer = null;
    }
    if (!notesDirty || !notesEl) return;
    notesDirty = false;
    MB.send({ cmd: "saveNotes", text: notesEl.value });
  }

  // ------------------------------------------------------------------
  // Live customization drawer & New Tab context menu (lazy-mounted)
  // ------------------------------------------------------------------

  function openDrawer() {
    if (drawerEl && !drawerEl.hidden) return;
    ensureDrawer();
    syncDrawer();
    // Leaving display:none restarts the entrance animation.
    drawerEl.hidden = false;
  }

  function closeDrawer() {
    if (!drawerEl) return;
    drawerEl.hidden = true;
    updateAsked = false;
    drawerEl.classList.remove("choosing");
    charactersEl.replaceChildren();
    characters = null;
  }

  // The characters that can be downloaded, each together with her background.
  function characterRow(item) {
    var row = document.createElement("div");
    row.className = "ntp-character";
    var picture = document.createElement(item.preview ? "img" : "span");
    if (item.preview) {
      picture.src = "data:image/png;base64," + item.preview;
      picture.alt = "";
    } else {
      picture.className = "blank";
    }
    var text = document.createElement("div");
    var name = document.createElement("div");
    name.className = "name";
    name.textContent = item.name;
    var note = document.createElement("span");
    note.textContent = item.failed ? MB.t("newtab.charactersFailed")
      : item.status === "included" ? MB.t("newtab.charactersIncluded")
      : item.status === "installed" ? MB.t("newtab.charactersInstalled")
      : item.size ? MB.t("newtab.charactersSize", { n: Math.max(1, Math.round(item.size / 1024)) }) : "";
    name.append(note);
    var actions = document.createElement("div");
    actions.className = "actions";
    function add(what, key, off) {
      var btn = document.createElement("button");
      btn.type = "button";
      btn.className = "drawer-btn";
      btn.dataset.do = what;
      btn.dataset.id = item.id;
      btn.dataset.scene = item.scene;
      btn.textContent = MB.t(key);
      btn.setAttribute("aria-label", btn.textContent + ": " + item.name);
      btn.disabled = !!off;
      actions.append(btn);
      return btn;
    }
    if (item.status === "new" || item.status === "update") {
      add("get", item.busy ? "newtab.charactersBusy" : item.status === "new" ? "newtab.charactersDownload" : "newtab.charactersUpdate", item.busy);
    }
    if (item.status !== "new") {
      var used = sceneOf(prefs) === item.scene;
      add("use", used ? "newtab.charactersUsed" : "newtab.charactersUse", used).classList.toggle("active", used);
      if (item.removable) add("remove", "newtab.remove", item.busy);
    }
    text.append(name, actions);
    row.append(picture, text);
    return row;
  }

  function renderCharacters(answer) {
    characters = answer;
    if (!drawerEl || !drawerEl.classList.contains("choosing")) return;
    var focused = document.activeElement && charactersEl.contains(document.activeElement) ? document.activeElement.dataset : null;
    var rows = answer.items.map(characterRow);
    function say(key) {
      var p = document.createElement("p");
      p.className = "ntp-characters-note";
      p.textContent = MB.t(key);
      return p;
    }
    if (answer.loading && !rows.length) rows.push(say("newtab.charactersLoading"));
    if (answer.errorKey) {
      rows.unshift(say(answer.errorKey));
      var again = document.createElement("button");
      again.type = "button";
      again.className = "drawer-btn";
      again.dataset.do = "list";
      again.textContent = MB.t("newtab.charactersRetry");
      rows.splice(1, 0, again);
    }
    if (!answer.loading) rows.push(say("newtab.charactersNote"));
    charactersEl.replaceChildren.apply(charactersEl, rows);
    // The row was drawn anew: the keyboard stays on her.
    if (focused && focused.id) {
      var next = Array.prototype.find.call(charactersEl.querySelectorAll("button"), function (b) { return b.dataset.id === focused.id && !b.disabled; });
      if (next) next.focus();
    }
  }

  function matchesPreset(p, preset) {
    return Object.keys(preset).every(function (key) { return p[key] === preset[key]; });
  }

  function setPressed(btn, on) {
    btn.classList.toggle("active", on);
    btn.setAttribute("aria-pressed", String(on));
  }

  function syncSceneButtons() {
    var choices = [["none", "newtab.sceneNone"], ["cream", "newtab.sceneCream"], ["mint", "newtab.sceneMint"], ["night", "newtab.sceneNight"], ["siamese", "newtab.sceneSiamese"]]
      .map(function (c) { return [c[0], MB.t(c[1])]; })
      .concat(ownLooks().map(function (l) { return [l.id, l.name || MB.t("newtab.sceneOwn", { n: l.id.slice(3) })]; }));
    var current = prefs.scene === "none" ? "none" : sceneOf(prefs);
    scenesBox.replaceChildren.apply(scenesBox, choices.map(function (c) {
      var btn = document.createElement("button");
      btn.type = "button";
      btn.className = "drawer-btn";
      btn.dataset.scene = c[0];
      btn.textContent = c[1];
      btn.title = c[1];
      setPressed(btn, c[0] === current);
      return btn;
    }));
  }

  // A new version of the browser: got by one click, opened by the next.
  function syncUpdate() {
    var u = lastInfo && lastInfo.updates;
    drawerEl.querySelector("#ntp-update-sec").hidden = !u;
    if (!u) return;
    var waits = u.stage === "askRestart" || u.stage === "staged";
    var working = ["downloading", "verifying", "installing", "restarting"].indexOf(u.stage) >= 0;
    var version = u.version || "";
    updateBtn.disabled = working || u.stage === "checking";
    updateBtn.textContent = MB.t(waits ? "newtab.updateRestart" : "newtab.updateButton");
    updateText.textContent = u.stage === "checking" ? MB.t("newtab.updateLooking")
      : waits ? MB.t("newtab.updateWaits", { version: version })
      : working ? MB.t("newtab.updateLoading", { version: version, percent: u.stage === "downloading" ? u.percent : 100 })
      : u.stage === "installFailed" ? MB.t("newtab.updateNotInstalled")
      : u.stage === "checkFailed" ? MB.t("newtab.updateFailed")
      : version ? MB.t("newtab.updateFound", { version: version })
      : u.stage === "upToDate" ? MB.t("newtab.updateNothing") : "";
    updateText.hidden = !updateText.textContent || !(updateAsked || working || waits);
  }

  function syncDrawer() {
    if (!drawerEl) return;
    presetsEl.querySelectorAll(".drawer-btn").forEach(function (btn) {
      setPressed(btn, matchesPreset(prefs, PRESETS[btn.dataset.preset]));
    });
    syncSceneButtons();
    syncUpdate();
    if (characters && drawerEl.classList.contains("choosing")) renderCharacters(characters);
    drawerEl.querySelectorAll('input[name="ntp-scene-mode"]').forEach(function (r) {
      r.checked = r.value === prefs.sceneMode;
    });
    sceneRowsEl.hidden = prefs.scene === "none";
    optLightEl.checked = prefs.sceneLight;
    drawerEl.querySelector("#ntp-opt-sound").checked = prefs.sceneSound;
    drawerEl.querySelector("#ntp-sound-row").hidden = drawerEl.querySelector("#ntp-cat-note").hidden = prefs.scene !== "siamese";
    colsSecEl.hidden = prefs.scene !== "none";
    drawerEl.querySelectorAll('input[name="ntp-bg-mode"]').forEach(function (r) {
      r.checked = r.value === prefs.backgroundMode;
    });
    gradientsBox.hidden = prefs.backgroundMode !== "gradient";
    gradientsBox.querySelectorAll(".ntp-grad-swatch").forEach(function (btn) {
      setPressed(btn, Number(btn.dataset.preset) === prefs.gradientPreset);
    });
    imageControls.hidden = prefs.backgroundMode !== "image";
    clearImageBtn.hidden = !prefs.hasWallpaper;
    imageDimEl.value = String(prefs.imageDim);
    MB.syncRange(imageDimEl);
    dimValEl.textContent = MB.percent(prefs.imageDim);
    optClockEl.checked = prefs.showClock;
    clock24RowEl.classList.toggle("disabled", !prefs.showClock);
    optClock24hEl.disabled = !prefs.showClock;
    optClock24hEl.checked = prefs.clock24h;
    optGreetingEl.checked = prefs.showGreeting;
    greetingInputEl.hidden = !prefs.showGreeting;
    if (document.activeElement !== greetingInputEl) greetingInputEl.value = prefs.greetingText;
    optSearchEl.checked = prefs.showSearch;
    optNotesEl.checked = prefs.showNotes;
    optHideTriggerEl.checked = !!prefs.hideCustomizeButton;
    drawerEl.querySelectorAll('input[name="ntp-cols"]').forEach(function (r) {
      r.checked = Number(r.value) === prefs.linksColumns;
    });
    drawerEl.querySelectorAll('input[name="ntp-shape"]').forEach(function (r) {
      r.checked = r.value === prefs.linksShape;
    });
  }

  // The open drawer covers this button and has its own close button.
  customizeBtn.addEventListener("click", openDrawer);

  ntpEl.addEventListener("contextmenu", function (e) {
    if (e.target.closest("input, textarea, .link, #ntp-drawer, #link-form, #ntp-corner-zone")) return;
    e.preventDefault();
    e.stopPropagation();
    MB.send({ cmd: "newTabContextMenu", x: e.clientX, y: e.clientY });
  });

  document.addEventListener("mousedown", function (e) {
    if (!drawerEl || drawerEl.hidden || drawerEl.contains(e.target)) return;
    closeDrawer();
  });

  window.addEventListener("keydown", function (e) {
    if (shown) {
      var mod = MB.isMac ? e.metaKey : e.ctrlKey;
      if (mod && !e.altKey && !e.shiftKey && ((e.key && e.key.toLowerCase() === "k") || e.code === "KeyK")) {
        if (!searchEl.hidden) {
          e.preventDefault();
          e.stopPropagation();
          queryEl.focus();
          queryEl.select();
          return;
        }
      }
    }
    if (e.key === "Escape" && drawerEl && !drawerEl.hidden) {
      e.preventDefault();
      e.stopPropagation();
      closeDrawer();
    }
  });

  function sameLinks(a, b) {
    if (a.length !== b.length) return false;
    for (var i = 0; i < a.length; i++) {
      if (a[i].url !== b[i].url || a[i].title !== b[i].title || a[i].favicon !== b[i].favicon) return false;
    }
    return true;
  }

  window.mbNtp = {
    // `searchDraft`: what was typed in the search box of tab `tabId` before leaving it.
    render: function (info, tabId, searchDraft) {
      if (!info) {
        searchTab = null;
        if (shown) {
          flushNotesSave();
          stopClock();
          ntpEl.hidden = true;
          shown = false;
          linksStale = linksStale || editing;
          editing = false;
          lastInfo = null;
          lastPrivate = null;
          lastWallpaperUrl = null;
          bgEl.style.backgroundImage = "";
          if (scene) scene.hide();
          closeForm();
          closeDrawer();
        }
        return;
      }
      lastInfo = info;
      var isPrivate = !!info.isPrivate;
      var wasShown = shown;
      var modeChanged = !shown || lastPrivate !== isPrivate;
      lastPrivate = isPrivate;
      prefs = normalizePrefs(info.prefs);

      if (!wasShown) {
        ntpEl.hidden = false;
        shown = true;
      }
      if (tabId !== searchTab) {
        searchTab = tabId;
        setSearch(searchDraft || "");
      }

      if (modeChanged) {
        if (isPrivate) {
          ensurePrivateCard();
          privateEl.hidden = false;
          linksStale = linksStale || editing;
          editing = false;
          closeForm();
          closeDrawer();
        } else if (privateEl) {
          privateEl.hidden = true;
        }
      }

      applyPrefs(prefs, info.wallpaperUrl || null, isPrivate);

      if (!isPrivate) {
        var next = Array.isArray(info.quickLinks) ? info.quickLinks.slice() : [];
        if (linksStale || !sameLinks(next, links)) {
          links = next;
          renderLinks();
        }
        var incomingNotes = typeof info.notes === "string" ? info.notes : "";
        lastNotes = incomingNotes;
        if (notesEl && !notesDirty && document.activeElement !== notesEl && notesEl.value !== incomingNotes) {
          notesEl.value = incomingNotes;
        }
        if (drawerEl && !drawerEl.hidden) syncDrawer();
      }
    },
    focusSearch: function () {
      if (searchEl.hidden) return;
      queryEl.focus();
      queryEl.setSelectionRange(queryEl.value.length, queryEl.value.length);
    },
    dropSearch: function () { setSearch(""); },
    // The answer to listCharacters, and every change after it.
    characters: renderCharacters,
    openCustomize: function () {
      if (!shown || lastPrivate) return;
      openDrawer();
    },
    refreshLocale: function () {
      syncBrand();
      linksStale = true;
      if (!shown || !lastInfo) return;
      if (!lastInfo.isPrivate) {
        renderLinks();
        renderGreeting(prefs, false);
        if (prefs.showClock) renderClockTick();
      }
    },
  };
})();
