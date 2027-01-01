// provefinch page: copy buttons, the "your CVE" field, the files of the case, the stamp, the questions.
// Nothing leaves the page.
(function () {
  "use strict";

  // Copy buttons: hidden without JavaScript; the text stays selectable.
  var buttons = document.querySelectorAll("button.copy[data-copy]");
  if (navigator.clipboard && window.isSecureContext) {
    buttons.forEach(function (b) {
      b.hidden = false;
      var label = b.getAttribute("aria-label");
      b.addEventListener("click", function () {
        var el = document.getElementById(b.getAttribute("data-copy"));
        if (!el) return;
        navigator.clipboard.writeText(el.textContent).then(function () {
          b.textContent = "Copied";
          b.setAttribute("aria-label", "Copied");
          setTimeout(function () { b.textContent = "Copy"; b.setAttribute("aria-label", label); }, 1600);
        }, function () {});
      });
    });
  }

  // The evidence board: the stamp lands and the marker runs when the board comes into view.
  var board = document.getElementById("board");
  if (board && "IntersectionObserver" in window) {
    board.classList.add("wait");
    var seen = new IntersectionObserver(function (es) {
      if (!es[0].isIntersecting) return;
      seen.disconnect();
      board.classList.remove("wait");
      board.classList.add("seen");
    }, { threshold: .3 });
    seen.observe(board);
  }

  // The files of the case: one open at a time. Without JavaScript they are all open.
  var files = document.getElementById("files");
  if (files) {
    var tabs = Array.prototype.slice.call(files.querySelectorAll("button"));
    var narrow = window.matchMedia("(max-width: 59.99rem)");
    var openFile = function (one) {
      tabs.forEach(function (t) {
        t.setAttribute("aria-expanded", String(t === one));
        document.getElementById(t.getAttribute("aria-controls")).hidden = t !== one;
      });
    };
    files.classList.add("js");
    openFile(narrow.matches ? null : tabs[0]);
    tabs.forEach(function (t) {
      t.addEventListener("click", function () {
        var y = t.getBoundingClientRect().top;
        var close = narrow.matches && t.getAttribute("aria-expanded") === "true";
        openFile(close ? null : t);
        // on a phone, closing a file above must not move the one that was tapped
        window.scrollBy({ top: t.getBoundingClientRect().top - y, behavior: "instant" });
      });
    });
    var wide = function () { if (!narrow.matches && !files.querySelector('[aria-expanded="true"]')) openFile(tabs[0]); };
    if (narrow.addEventListener) narrow.addEventListener("change", wide);
  }

  // The stamp: provefinch has only one.
  var sheet = document.getElementById("sheet"), said = document.getElementById("sheet-msg");
  if (sheet && said) {
    var SAY = ["Unverified. Try again.", "Still unverified.", "provefinch has only this stamp.",
      "\"Verified\" is for you to write, after the lab."];
    var SPOTS = [[62, 30], [30, 52], [66, 70], [36, 82], [52, 46], [28, 24], [70, 88]];
    var hits = 0, inks = [];
    var firstInk = sheet.querySelector(".first-ink");
    if (firstInk) firstInk.remove();
    sheet.setAttribute("aria-label", "Stamp your next case file");
    said.hidden = false;
    sheet.addEventListener("click", function (e) {
      var b = sheet.getBoundingClientRect(), spot = SPOTS[hits % SPOTS.length];
      var x = spot[0], y = spot[1];
      if (e.detail > 0) { x = (e.clientX - b.left) / b.width * 100; y = (e.clientY - b.top) / b.height * 100; }
      var ink = document.createElement("i");
      ink.className = "ink";
      ink.style.left = Math.max(26, Math.min(74, x)) + "%";
      ink.style.top = Math.max(10, Math.min(92, y)) + "%";
      ink.style.setProperty("--turn", [-4, 3, -2, 5, -6, 2][hits % 6] + "deg");
      sheet.appendChild(ink);
      inks.push(ink);
      if (inks.length > 12) inks.shift().remove();
      said.textContent = SAY[Math.min(hits, SAY.length - 1)];
      hits++;
    });
  }

  // A link to a question, or to the tested models, opens it.
  function openLinked() {
    var hash = location.hash, models = document.getElementById("models-all");
    if (hash === "#models" && models) { models.open = true; return; }
    var q = /^#q-[a-z]+$/.test(hash) && document.querySelector(hash);
    if (q) { q.open = true; q.scrollIntoView(); }
  }
  window.addEventListener("hashchange", openLinked);
  openLinked();

  // The field accepts only CVE-YYYY-NNNN (4 to 19 digits) and GHSA-xxxx-xxxx-xxxx.
  var form = document.getElementById("cve-form");
  var input = document.getElementById("cve");
  var out = document.getElementById("cve-out");
  var msg = document.getElementById("cve-msg");
  if (!form || !input || !out || !msg) return;
  form.hidden = false;

  var CVE = /^CVE-\d{4}-\d{4,19}$/i;
  var GHSA = /^GHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}$/i;
  var BAD = "Write it like CVE-2026-114516 or GHSA-mc8w-wjhw-45x5.";

  function normalise(v) {
    v = v.trim();
    if (CVE.test(v)) return v.toUpperCase();
    if (GHSA.test(v)) return "GHSA-" + v.slice(5).toLowerCase();
    return null;
  }

  var osv = document.getElementById("osv"), osvId = document.getElementById("osv-id");
  var initCopy = document.querySelector('button.copy[data-copy="cmd-init"]');

  function update(final) {
    var v = normalise(input.value);
    if (v) {
      out.textContent = v;
      input.removeAttribute("aria-invalid");
      msg.textContent = "";
      if (initCopy) initCopy.disabled = false;
      osv.href = "https://osv.dev/vulnerability/" + v;
      osvId.textContent = v;
      return;
    }
    // Not valid: never leave an earlier number in the command.
    out.textContent = "<number>";
    if (initCopy) initCopy.disabled = true;
    osv.href = "https://osv.dev/list";
    osvId.textContent = "it";
    if (final) {
      input.setAttribute("aria-invalid", "true");
      msg.textContent = BAD;
    }
  }

  input.addEventListener("input", function () { update(false); });
  input.addEventListener("change", function () { update(true); });
  form.addEventListener("submit", function (e) { e.preventDefault(); update(true); });
})();
