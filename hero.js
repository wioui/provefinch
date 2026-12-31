// provefinch hero: one window, five steps (CVE, Prompt, Evidence, Draft, Proof).
// The film is drawn by render(T) from the time T alone: transform and opacity only.
// Without JavaScript or with reduced motion, the five still windows stay on the page instead.
(function () {
  "use strict";
  var film = document.getElementById("film");
  if (!film) return;
  var reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var hash = location.hash.match(/^#t=([\d.]+)$/);
  if (reduce && !hash) return;

  var $ = function (id) { return document.getElementById(id); };
  document.documentElement.classList.add("anim");
  film.hidden = false;

  // R is the time of the film. The prompt step holds the other movements still for D seconds at HOLD:
  // T = R before the hold, T = R - D after it.
  var HOLD = 2.2, D = 3.5, RATE = .8; // RATE: 1 = full speed
  var S = [0, 3.4, 8.5, 14.0, 19.0], LIT = 21.4, FADE = 24.7, LOOP = 25.3;
  var TITLES = ["Give it a CVE number", "Give your agent the prompt", "It collects the evidence", "Your agent writes the draft", "You prove it in a lab"];

  var el = {};
  ["wb", "p-term", "p-agent", "gp", "a1", "g2", "l1", "l2", "l3", "l4", "p-toml", "f0", "f1", "f2", "f3", "p-folder", "e0", "e1", "e2", "e3",
   "t0", "t1", "p-doc", "stamp", "b0", "b1", "b2", "b3", "s0", "s1", "s2", "s3", "links", "k0", "k1", "k2", "k3",
   "p-lab1", "p-lab2", "q1", "q2", "lab-cap", "film-t", "rail", "pause"].forEach(function (id) { el[id] = $(id); });
  var rf = [0, 1, 2, 3, 4].map(function (i) { return $("rf" + i); });
  var railLi = el.rail.children;

  // texts that are typed: keep the full text, then show a slice of it
  function typed(span) { return { span: span, full: span.textContent, shown: -1 }; }
  var cmd1 = typed(el.l1.querySelector(".ty")), cmd2 = typed(el.l3.querySelector(".ty"));
  var caret1 = el.l1.querySelector(".caret"), caret2 = el.l3.querySelector(".caret");
  var fills = [0, 1, 2, 3].map(function (i) { return typed(el["f" + i].querySelector(".v")); });
  var FILL_AT = [3.2, 3.5, 3.95, 4.75];
  var EV_AT = [6.7, 7.35, 8.0, 8.65];
  var BLK_AT = [12.55, 13.25, 13.95, 14.65];
  var BLK_SRC = [0, 0, 1, 3];
  var blocks = [0, 1, 2, 3].map(function (i) {
    var b = el["b" + i];
    return { h: b.querySelector(".hh"), gl: b.querySelectorAll(".gl"), src: el["s" + i] };
  });

  function clamp01(u) { return u < 0 ? 0 : u > 1 ? 1 : u; }
  function out3(u) { return 1 - Math.pow(1 - u, 3); }              // slows down at the end
  function io3(u) { return u < .5 ? 4 * u * u * u : 1 - Math.pow(-2 * u + 2, 3) / 2; }
  function k(T, a, b) { return out3(clamp01((T - a) / (b - a))); }
  function mv(T, a, b) { return io3(clamp01((T - a) / (b - a))); }
  function r2(x) { return Math.round(x * 100) / 100; }
  // move: x in % of the element's own width, y in px, yp in % of its own height
  function put(e, x, y, s, o, yp) {
    e.style.transform = "translate(" + r2(x) + "%," + r2(y) + "px)" + (yp ? " translateY(" + r2(yp) + "%)" : "") + (s !== 1 ? " scale(" + r2(s) + ")" : "");
    e.style.opacity = String(r2(clamp01(o)));
  }
  function putpx(e, x, y, o) { e.style.transform = "translate(" + r2(x) + "px," + r2(y) + "px)"; e.style.opacity = String(r2(clamp01(o))); }
  function type(t, T, t0, cps) {
    var n = T < t0 ? 0 : Math.min(t.full.length, Math.floor((T - t0) * cps) + 1);
    if (n !== t.shown) { t.shown = n; t.span.textContent = t.full.slice(0, n); }
    return n >= t.full.length;
  }
  function step(T) { var s = 0; for (var i = 0; i < S.length; i++) if (T >= S[i]) s = i; return s; }

  var narrow = window.matchMedia("(max-width: 44rem)");
  var linksFor = "";
  function drawLinks() {
    var box = el.wb.getBoundingClientRect();
    var key = Math.round(box.width) + "x" + Math.round(box.height);
    if (key === linksFor) return;
    linksFor = key;
    for (var i = 0; i < 4; i++) {
      var a = el["s" + i].getBoundingClientRect(), b = el["e" + BLK_SRC[i]].getBoundingClientRect();
      var x1 = a.right - box.left + 4, y1 = a.top + a.height / 2 - box.top;
      var x2 = b.left - box.left - 3, y2 = b.top + b.height / 2 - box.top;
      var dx = Math.max(16, (x2 - x1) / 2);
      el["k" + i].setAttribute("d", "M" + r2(x1) + " " + r2(y1) + " C" + r2(x1 + dx) + " " + r2(y1) + " " + r2(x2 - dx) + " " + r2(y2) + " " + r2(x2) + " " + r2(y2));
    }
  }

  // the finch on the window hops at each new step
  var bird = $("bird");
  function hop() {
    if (!bird || !bird.animate || reduce) return;
    bird.animate([{ transform: "translateY(0)" }, { transform: "translateY(-14px)", easing: "cubic-bezier(.5,0,.9,.5)" }, { transform: "translateY(0)" }, { transform: "translateY(-4px)" }, { transform: "translateY(0)" }],
      { duration: 420, easing: "cubic-bezier(.1,.6,.4,1)" });
  }

  var shownStep = -1, loops = 0;
  function render(R) {
    var T = R < HOLD ? R : Math.max(HOLD, R - D);
    var n = narrow.matches, s = step(R), u, i;

    // the whole window fades out at the end of the loop, and in again at the start of the next one
    el.wb.style.opacity = String(r2(loops > 0 && R < .4 ? k(R, 0, .4) : 1 - k(R, FADE, LOOP)));

    // ---- steps 1 and 2: your terminal, then your agent with cve.toml beside it
    // your terminal leaves to the left; your agent comes in from the right, in its own window
    var split = n ? 0 : 39.3 * (1 - mv(T, 2.2, 2.85)), side = n ? 14 : 45;
    var go = mv(R, S[1], S[1] + .6), come = k(R, S[1] + .1, S[1] + .85), agentOut = k(T, 10.5, 10.95);
    put(el["p-term"], (n ? 0 : 39.3) - side * go, 0, 1, 1 - go);
    put(el["p-agent"], split + side * (1 - come) - 6 * agentOut, 0, 1, come - agentOut);
    var gpOut = k(T, 5.0, 5.35);
    u = k(R, S[1] + .8, S[1] + 1.25); put(el.gp, 0, 14 * (1 - u) - 14 * gpOut, 1, u - gpOut);
    u = k(T, 2.6, 2.95); put(el.a1, 0, 6 * (1 - u), 1, u);
    var done1 = type(cmd1, T, .35, 28);
    caret1.classList.toggle("on", T < 1.75);
    u = k(T, 1.75, 2.15); put(el.l2, 0, 6 * (1 - u), 1, u);
    u = k(T, 2.75, 3.25);
    var tomlOut = k(T, 5.0, 5.3);
    put(el["p-toml"], n ? 0 : 10 * (1 - u), -12 * tomlOut, 1, u - tomlOut, n ? 6 * (1 - u) : 0);
    for (i = 0; i < 4; i++) type(fills[i], T, FILL_AT[i], 40);

    // ---- step 2: the evidence slides into the folder
    u = k(T, 5.05, 5.4);
    var toCentre = n ? 0 : -63.6 * (mv(T, 10.6, 11.2) - mv(T, 11.3, 11.95));
    var folderOut = k(T, 15.5, 15.8);
    var folderHide = n ? k(T, 10.5, 10.9) : folderOut;
    // the folder takes the place of cve.toml: a cross-fade, rising 8 px
    put(el["p-folder"], toCentre + 8 * folderOut, 8 * (1 - u), 1, u - folderHide);
    u = k(T, 5.35, 5.75); put(el.g2, 0, 10 * (1 - u), 1, u);
    type(cmd2, T, 5.6, 40);
    caret2.classList.toggle("on", T >= 5.6 && T < 9.75);
    for (i = 0; i < 4; i++) {
      u = k(T, EV_AT[i], EV_AT[i] + .55);
      putpx(el["e" + i], -40 * (1 - u), 0, u);
    }
    putpx(el.t0, 0, 4 * (1 - k(T, 9.0, 9.35)), k(T, 9.0, 9.35) - k(T, 10.0, 10.4));
    putpx(el.t1, 0, 4 * (1 - k(T, 9.15, 9.5)), k(T, 9.15, 9.5) - k(T, 10.0, 10.4));
    u = k(T, 9.75, 10.15); put(el.l4, 0, 6 * (1 - u), 1, u);

    // ---- step 3: README.md opens out of the folder; each block links to its evidence
    u = n ? mv(T, 10.85, 11.35) : mv(T, 11.3, 12.0);
    var docOut = k(T, 15.55, 15.8);
    // the document slides out from under the folder (desktop), or rises in its place (phone)
    put(el["p-doc"], n ? 0 : 52 * (1 - u), 0, (n ? .94 + .06 * u : .88 + .12 * u) - .03 * docOut, (n ? k(T, 10.85, 11.2) : (T >= 11.3 ? 1 : 0)) - docOut);
    u = k(T, 12.1, 12.5); put(el.stamp, 0, 0, 1.08 - .08 * u, u);
    if (!n && T >= 12.0 && T < 16.0) drawLinks();
    el.links.style.opacity = String(n ? 0 : r2(1 - k(T, 15.5, 15.7)));
    for (i = 0; i < 4; i++) {
      var t0 = BLK_AT[i], bl = blocks[i];
      u = k(T, t0, t0 + .4); put(bl.h, 0, 4 * (1 - u), 1, u);
      put(bl.gl[0], 0, 0, 1, T >= t0 + .1 ? 1 : 0); bl.gl[0].style.transform = "scaleX(" + r2(k(T, t0 + .1, t0 + .6)) + ")";
      put(bl.gl[1], 0, 0, 1, T >= t0 + .25 ? 1 : 0); bl.gl[1].style.transform = "scaleX(" + r2(k(T, t0 + .25, t0 + .75)) + ")";
      put(bl.src, 0, 0, 1, k(T, t0 + .35, t0 + .7));
      el["k" + i].style.strokeDashoffset = String(r2(1 - k(T, t0 + .4, t0 + 1.0)));
    }
    for (i = 0; i < 4; i++) {
      var hit = false;
      for (var j = 0; j < 4; j++) if (BLK_SRC[j] === i && T >= BLK_AT[j] + .9 && T < 15.5) hit = true;
      el["e" + i].classList.toggle("hit", hit && !n);
    }

    // ---- step 4: the document divides into two lab panes
    // lab 1 takes the place of the document; lab 2 slides out from under it
    u = mv(T, 15.95, 16.6);
    put(el["p-lab1"], 0, 0, 1, k(T, 15.6, 15.85));
    put(el["p-lab2"], n ? 0 : -103.5 * (1 - u), 0, 1, T >= 15.85 ? 1 : 0, n ? -104 * (1 - u) : 0);
    put(el.q1, 0, 4 * (1 - k(T, 16.75, 17.15)), 1, k(T, 16.75, 17.15));
    put(el.q2, 0, 4 * (1 - k(T, 17.0, 17.4)), 1, k(T, 17.0, 17.4));
    u = k(T, 17.4, 17.9); put(el["lab-cap"], 0, 6 * (1 - u), 1, u);

    // ---- the rail and the title
    for (i = 0; i < S.length; i++) {
      var end = i < S.length - 1 ? S[i + 1] : LIT;
      var f = R >= LIT ? 1 : clamp01((R - S[i]) / (end - S[i]));
      rf[i].style.transform = "scaleX(" + r2(f) + ")";
      railLi[i].classList.toggle("on", i === s);
      var b = railLi[i].querySelector("button");
      if (i === s) b.setAttribute("aria-current", "step"); else b.removeAttribute("aria-current");
    }
    if (s !== shownStep) { if (shownStep >= 0) hop(); shownStep = s; el["film-t"].textContent = TITLES[s]; }
    u = k(R, S[s], S[s] + .45);
    put(el["film-t"], 0, 6 * (1 - u), 1, s === 0 && loops === 0 && R < .45 ? 1 : u);
  }

  // ---- playing
  var T = 0, playing = false, wanted = true, last = 0, raf = 0;
  function frame(now) {
    if (!playing) return;
    T += Math.min(.1, (now - last) / 1000) * RATE;
    last = now;
    if (T >= LOOP) { T = 0; loops++; }
    render(T);
    raf = requestAnimationFrame(frame);
  }
  function play() {
    if (playing) return;
    playing = true; last = performance.now();
    el.pause.textContent = "Pause";
    raf = requestAnimationFrame(frame);
  }
  function stop() { playing = false; cancelAnimationFrame(raf); el.pause.textContent = "Play"; }
  function seek(s) {
    loops = Math.max(loops, 1);
    T = wanted ? S[s] + .01 : (s < S.length - 1 ? S[s + 1] - .05 : FADE - .3);
    render(T);
  }

  el.pause.addEventListener("click", function () { wanted = !playing; if (playing) stop(); else play(); });
  Array.prototype.forEach.call(el.rail.querySelectorAll("button"), function (btn) {
    btn.addEventListener("click", function () { seek(+btn.getAttribute("data-s")); });
  });
  film.addEventListener("keydown", function (ev) {
    if (ev.key === "ArrowRight") { seek(Math.min(S.length - 1, step(T) + 1)); ev.preventDefault(); }
    if (ev.key === "ArrowLeft") { seek(Math.max(0, step(T) - 1)); ev.preventDefault(); }
  });
  function relayout() { linksFor = ""; render(T); }
  if (narrow.addEventListener) narrow.addEventListener("change", relayout);
  window.addEventListener("resize", function () { linksFor = ""; });

  // a fixed frame for checks: #t=12.5
  if (hash) { T = Math.min(LOOP, parseFloat(hash[1])); loops = 1; render(T); return; }

  render(0);
  if ("IntersectionObserver" in window) {
    new IntersectionObserver(function (entries) {
      if (entries[0].isIntersecting) { if (wanted) play(); } else stop();
    }, { threshold: .35 }).observe(film);
  } else play();
})();
