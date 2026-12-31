// provefinch "one line" section: replays, as text, what Etherpad does with an address.
// model() follows sanitizePathname.ts and Minify.ts at commit 9c8d16d, on Linux. Nothing is sent.
// The page always holds the final state; the animation only delays how it appears.
(function () {
  "use strict";
  var bench = document.getElementById("bench");
  if (!bench) return;
  var $ = function (id) { return document.getElementById(id); };
  var reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)");

  var PLUGIN = "plugins/ep_etherpad-lite/";
  var HOME = "/opt/etherpad-lite/src/"; // the official Docker image
  var PAD = "static/skins/no-skin/pad.js";
  var ASK = {
    file: PAD,
    slash: "static/..%2F..%2F..%2F..%2Fetc/passwd",
    back: "static/..%5C..%5C..%5C..%5Cetc/passwd"
  };

  // path.posix.normalize, for the paths used here
  function normalize(p) {
    var abs = p.charAt(0) === "/", out = [];
    p.split("/").forEach(function (s) {
      if (s === "" || s === ".") return;
      if (s !== "..") out.push(s);
      else if (out.length && out[out.length - 1] !== "..") out.pop();
      else if (!abs) out.push(s);
    });
    return (abs ? "/" : "") + out.join("/");
  }

  function model(ver, req) {
    var name = ASK[req].split("/").map(decodeURIComponent).join("/");
    var m = { ver: ver, req: req, asked: ASK[req], name: name, stopped: false };
    var clean = normalize(PLUGIN + name);
    if (clean.split("/")[0] === "..") { m.stopped = true; m.code = 404; return m; }
    m.line = clean.slice(PLUGIN.length);
    if (ver === "old") m.line = m.line.replace(/\\/g, "/");
    m.changed = m.line !== name;
    m.opened = normalize(HOME + m.line);
    m.code = m.opened === "/etc/passwd" || m.opened === HOME + PAD ? 200 : 404;
    return m;
  }

  var T2 = "does not disclose /etc/passwd through the ep_etherpad-lite static route";
  var T4 = "still serves a legitimate plugin static asset";
  var FIX = "The test that came with the fix:";

  function words(m) {
    if (m.stopped) return {
      h: "Stopped by the check", p: "The usual way to climb out of a folder. Etherpad already looked for it, in both versions.",
      next: "Try it with backslashes", to: [m.ver, "back"]
    };
    if (m.req === "file") return m.ver === "old" ? {
      h: "The normal file is served", p: "This is what the public folder is for.",
      next: "Now climb with /", to: ["old", "slash"]
    } : {
      h: "The normal file is still served", p: "The fix closes the flaw, and the page keeps its files.", ql: FIX, q: T4,
      next: "Take the fix away", to: ["old", "back"]
    };
    return m.ver === "old" ? {
      h: "The server sends /etc/passwd", p: "Four folders up, then down to any file it can read. No login.", ql: FIX, q: T2,
      next: "Apply the fix", to: ["new", "back"]
    } : {
      h: "No file has that name", p: "The backslashes stay backslashes, so nothing climbs. The flaw is closed.", ql: FIX, q: T2,
      next: "Does a normal file still work?", to: ["new", "file"]
    };
  }

  function note(m, i) {
    if (i === 1) return m.req === "back" ? ["In an address, ", "%5C", " is a backslash."]
      : m.req === "slash" ? ["In an address, ", "%2F", " is a slash."] : ["A script of the page."];
    if (i === 2) return m.stopped ? ["Here it is. The request stops: 404."]
      : m.req === "back" ? ["There is none: on Linux, a backslash is only a character in a name. The request passes."]
      : ["There is none. The request passes."];
    if (m.stopped) return ["Not this time: the request stopped above."];
    if (m.changed) return ["Every backslash becomes a slash, after the check."];
    if (m.req === "file") return ["No backslash, so nothing changes."];
    return ["The new condition keeps this line for Windows. On Linux, nothing changes."];
  }

  function fill(el, parts) {
    el.textContent = "";
    parts.forEach(function (t, i) {
      if (i % 2) { var c = document.createElement("code"); c.textContent = t; el.appendChild(c); } else el.appendChild(document.createTextNode(t));
    });
  }

  // a path, with the characters that matter marked: b = backslash, s = a slash made by the line
  function path(el, text, before) {
    el.textContent = "";
    for (var i = 0; i < text.length; i++) {
      var made = before && before.charAt(i) === "\\" && text.charAt(i) === "/";
      if (made || text.charAt(i) === "\\") {
        var s = document.createElement("span");
        s.className = made ? "made" : "bs";
        s.textContent = text.charAt(i);
        el.appendChild(s);
      } else el.appendChild(document.createTextNode(text.charAt(i)));
      if (/%(5C|2F)$/.test(text.slice(0, i + 1))) el.appendChild(document.createElement("wbr"));
    }
    el.normalize();
  }

  var ladder = $("ladder"), mk = $("mk"), rows = {};
  Array.prototype.forEach.call(ladder.querySelectorAll("[data-p]"), function (r) { rows[r.getAttribute("data-p")] = r; });

  // the folders the request goes through, from the public folder to the file
  function route(m) {
    if (m.stopped) return [];
    var at = HOME + "static/", list = [at];
    m.line.split("/").slice(1).forEach(function (s) {
      if (s === ".." && at !== "/") { at = at.replace(/[^/]+\/$/, ""); list.push(at); }
    });
    list.push(m.code === 404 ? "odd" : m.opened === HOME + PAD ? "pad.js" : m.opened);
    return list;
  }
  function spot(key) {
    var s = rows[key].firstElementChild, b = ladder.getBoundingClientRect(), r = s.getBoundingClientRect();
    return "translate(" + Math.round(r.left - b.left - 22) + "px," + Math.round(r.top - b.top + r.height / 2 - 7) + "px)";
  }

  var now = null;
  function place() {
    if (!now) return;
    var r = route(now);
    mk.hidden = !r.length;
    if (r.length) mk.style.transform = spot(r[r.length - 1]);
  }

  function late(el, delay, from, ms) {
    el.animate([from, {}], { duration: ms || 260, delay: delay, fill: "backwards", easing: "cubic-bezier(.2,.7,.2,1)" });
  }

  function show(ver, req, move) {
    var m = now = model(ver, req), w = words(m), r = route(m), key;
    bench.setAttribute("data-code", m.code);
    bench.setAttribute("data-opened", m.opened || "");
    bench.setAttribute("data-stopped", m.stopped ? "yes" : "no");
    bench.setAttribute("data-out", m.opened === "/etc/passwd" ? "yes" : "no");

    path($("p-1"), "…/" + m.asked);
    path($("p-2"), m.name);
    path($("p-3"), m.stopped ? "" : m.line, m.name);
    [1, 2, 3].forEach(function (i) { fill($("n-" + i), note(m, i)); });
    $("guard").hidden = ver === "old";
    $("tr-3").classList.toggle("off", m.stopped);

    var end = r[r.length - 1];
    for (key in rows) {
      rows[key].classList.toggle("hit", key === end);
      rows[key].classList.toggle("on", r.indexOf(key) >= 0);
    }
    place();

    $("v-code").textContent = m.code;
    $("v-h").textContent = w.h;
    $("v-p").textContent = w.p;
    $("v-q").parentNode.hidden = !w.q;
    $("v-ql").textContent = w.ql || "";
    $("v-q").textContent = w.q || "";
    $("v-next").textContent = w.next;
    $("v-next").onclick = function () { pick(w.to[0], w.to[1]); };

    if (!bench.getAnimations) return;
    bench.getAnimations({ subtree: true }).forEach(function (a) { a.cancel(); });
    if (!move || (reduce && reduce.matches)) return;

    var up = { opacity: 0, transform: "translateY(6px)" };
    [1, 2, 3].forEach(function (i) { late($("p-" + i), 140 * (i - 1), up); late($("n-" + i), 140 * (i - 1) + 60, up); });
    var t = 620, made = $("p-3").querySelectorAll(".made");
    // each backslash turns over and becomes a slash
    Array.prototype.forEach.call(made, function (s, i) {
      s.animate([{ transform: "scaleX(-1)", backgroundColor: "transparent" }, { transform: "scaleX(-1) scale(1.5)", offset: .4 }, { transform: "scaleX(1)" }],
        { duration: 300, delay: t + i * 110, fill: "backwards", easing: "ease-in-out" });
    });
    if (made.length) t += made.length * 110 + 260;
    if (r.length) {
      var hop = 170, total = hop * (r.length - 1), frames = r.map(function (p) { return { transform: spot(p), easing: "cubic-bezier(.5,0,.2,1)" }; });
      mk.animate(frames, { duration: total, delay: t, fill: "backwards" });
      t += total;
      late(rows[end].firstElementChild, t - 60, { backgroundColor: "transparent", color: "#fcfcfa" }, 180);
    }
    [$("v-code"), $("v-code").nextElementSibling, $("v-next")].forEach(function (e, i) { late(e, t + 60 * i, { opacity: 0, transform: "translateY(8px)" }, 260); });
  }

  var ctl = $("bench-ctl");
  function value(name) { var c = ctl.querySelector('input[name="' + name + '"]:checked'); return c && c.value; }
  function pick(ver, req) {
    ctl.querySelector('input[name="ver"][value="' + ver + '"]').checked = true;
    ctl.querySelector('input[name="req"][value="' + req + '"]').checked = true;
    show(ver, req, true);
  }
  ctl.reset();
  ctl.hidden = false;
  $("v-next").hidden = false;
  ctl.addEventListener("change", function () { show(value("ver"), value("req"), true); });
  ctl.addEventListener("submit", function (e) { e.preventDefault(); });

  show("old", "back", false);
  if ("ResizeObserver" in window) new ResizeObserver(place).observe(ladder);
  else window.addEventListener("resize", place);
  if (document.fonts && document.fonts.ready) document.fonts.ready.then(place);

  // play it once, when it comes into view
  if ("IntersectionObserver" in window) {
    var io = new IntersectionObserver(function (es) {
      if (!es[0].isIntersecting) return;
      io.disconnect();
      show(value("ver"), value("req"), true);
    }, { threshold: .4 });
    io.observe(bench.querySelector(".bench-in"));
  }
})();
