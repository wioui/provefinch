#!/usr/bin/env python3
"""Record the film of the landing page (the .win-film window) as the GIF at the top of the README.

    python3 tools/site/record_film.py

Needs Google Chrome or Chromium (set CHROME to its path if it is not found) and Pillow.
It serves docs/ on 127.0.0.1, runs hero.js on a fake clock so that every frame is exact,
records one full loop and writes docs/assets/film.gif. Run it again after build_hero.py.
"""
import base64
import fcntl
import functools
import http.server
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
OUT = DOCS / "assets" / "film.gif"
WIDTH = 880  # CSS px of the window: about the width of a README on GitHub
SCALE = 2  # device px per CSS px, sharp on high-density screens
FRAME_MS = 70  # about 14 frames a second: smooth enough, and half the size of 20
RADIUS = 10  # border-radius of .win, in CSS px
HEIGHT = 1600  # viewport height: the whole window must be on screen

# Runs before the page's scripts: requestAnimationFrame, performance.now and the CSS
# animations (the caret) all follow one clock that only moves when __film.tick(ms) is called.
CLOCK = """
(() => {
  let now = 0, queue = [], next = 0;
  const start = new WeakMap(), raf = window.requestAnimationFrame.bind(window);
  performance.now = () => now;
  window.requestAnimationFrame = (cb) => { queue.push([++next, cb]); return next; };
  window.cancelAnimationFrame = (id) => { queue = queue.filter((q) => q[0] !== id); };
  window.__film = {
    waiting: () => queue.length,
    painted: () => new Promise((done) => raf(() => raf(() => done(true)))),
    tick(ms) {
      now += ms;
      const run = queue; queue = [];
      run.forEach((q) => q[1](now));
      document.getAnimations().forEach((a) => {
        if (!start.has(a)) { start.set(a, now); a.pause(); }
        a.currentTime = now - start.get(a);
      });
      const $ = (id) => document.getElementById(id);
      return [$("rf4").style.transform, parseFloat($("wb").style.opacity || "1")];
    },
  };
})();
"""


def find_chrome():
    for exe in (os.environ.get("CHROME"),
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                "/Applications/Chromium.app/Contents/MacOS/Chromium",
                shutil.which("google-chrome"), shutil.which("chromium"), shutil.which("chromium-browser")):
        if exe and Path(exe).exists():
            return exe
    sys.exit("error: Chrome not found; set CHROME to its path")


class Chrome:
    """Headless Chrome, driven over --remote-debugging-pipe (fd 3 in, fd 4 out)."""

    def __init__(self, exe, profile):
        to_r, self.w = os.pipe()
        self.r, from_w = os.pipe()

        def fds():
            a = fcntl.fcntl(to_r, fcntl.F_DUPFD, 10)
            b = fcntl.fcntl(from_w, fcntl.F_DUPFD, 10)
            os.dup2(a, 3)
            os.dup2(b, 4)

        args = [exe, "--headless=new", "--remote-debugging-pipe", f"--user-data-dir={profile}",
                "--no-first-run", "--no-default-browser-check", "--disable-extensions",
                "--hide-scrollbars", "--force-color-profile=srgb", "--mute-audio", "about:blank"]
        self.proc = subprocess.Popen(args, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                                     stderr=subprocess.DEVNULL, close_fds=False, preexec_fn=fds)
        os.close(to_r)
        os.close(from_w)
        self.buf = bytearray()
        self.n = 0
        self.session = None

    def send(self, method, params=None):
        self.n += 1
        msg = {"id": self.n, "method": method, "params": params or {}}
        if self.session:
            msg["sessionId"] = self.session
        data = json.dumps(msg).encode() + b"\0"
        while data:
            data = data[os.write(self.w, data):]
        while True:
            reply = self.read()
            if reply.get("id") == self.n:
                if "error" in reply:
                    sys.exit(f"error: {method}: {reply['error'].get('message')}")
                return reply.get("result", {})

    def read(self):
        while (end := self.buf.find(b"\0")) < 0:
            chunk = os.read(self.r, 1 << 20)
            if not chunk:
                sys.exit("error: Chrome closed the pipe")
            self.buf += chunk
        msg = json.loads(self.buf[:end])
        del self.buf[:end + 1]
        return msg

    def eval(self, expr):
        res = self.send("Runtime.evaluate", {"expression": expr, "returnByValue": True, "awaitPromise": True})
        if "exceptionDetails" in res:
            sys.exit(f"error: {expr}: {res['exceptionDetails'].get('text')}")
        return res["result"].get("value")

    def wait(self, expr, what):
        for _ in range(200):
            if self.eval(expr):
                return
            time.sleep(.05)
        sys.exit(f"error: timed out waiting for {what}")

    def close(self):
        self.session = None
        try:
            self.send("Browser.close")
        except SystemExit:
            pass
        self.proc.wait(timeout=10)


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def record(chrome, port):
    target = chrome.send("Target.createTarget", {"url": "about:blank"})["targetId"]
    chrome.session = chrome.send("Target.attachToTarget", {"targetId": target, "flatten": True})["sessionId"]
    chrome.send("Emulation.setDeviceMetricsOverride",
                {"width": WIDTH + 40, "height": HEIGHT, "deviceScaleFactor": SCALE, "mobile": False})
    chrome.send("Emulation.setEmulatedMedia", {"features": [
        {"name": "prefers-reduced-motion", "value": "no-preference"},
        {"name": "prefers-color-scheme", "value": "light"}]})
    chrome.send("Page.enable")  # without it the script below is not added
    chrome.send("Page.addScriptToEvaluateOnNewDocument", {"source": CLOCK})
    chrome.send("Page.navigate", {"url": f"http://127.0.0.1:{port}/index.html"})
    chrome.wait("location.port && document.readyState === 'complete'", "the page")
    chrome.eval("Promise.all(['400 1em \"Atkinson Mono\"', '600 1em \"Atkinson Next\"']"
                ".map((f) => document.fonts.load(f))).then(() => document.fonts.ready).then(() => true)")
    chrome.wait("window.__film.waiting() > 0", "the film to start")  # hero.js called play()
    # the Pause button does nothing in a GIF
    x, y, w, h = chrome.eval("document.getElementById('pause').style.visibility = 'hidden';"
                             "(() => { const r = document.querySelector('.win-film').getBoundingClientRect();"
                             " return [r.x, r.y, r.width, r.height]; })()")
    if y + h > HEIGHT:
        sys.exit("error: the film is below the viewport; raise HEIGHT")
    clip = {"x": x, "y": y, "width": w, "height": h, "scale": 1}

    def tick(paint=False):
        # paint: wait until Chrome has drawn the new frame, so that no screenshot shows the one before
        then = ".then(async (s) => { await window.__film.painted(); return s; })" if paint else ""
        return chrome.eval(f"Promise.resolve(window.__film.tick({FRAME_MS})){then}")

    # play the first loop through; the second one starts with the fade-in, like every later loop
    while tick()[0] != "scaleX(1)":
        pass
    while (state := tick(True))[0] != "scaleX(0)":
        pass
    frames, lit = [], False
    for _ in range(5000):
        png = chrome.send("Page.captureScreenshot", {"format": "png", "clip": clip})["data"]
        frames.append((Image.open(io.BytesIO(base64.b64decode(png))).convert("RGB"), state[1]))
        state = tick(True)
        lit = lit or state[0] == "scaleX(1)"
        if lit and state[0] == "scaleX(0)":
            return frames
    sys.exit("error: the film did not loop")


def corners(size):
    """Mask of the pixels outside the rounded window: they become transparent."""
    big = Image.new("L", (size[0] * 4, size[1] * 4), 255)
    ImageDraw.Draw(big).rounded_rectangle((0, 0, big.width - 1, big.height - 1), RADIUS * SCALE * 4, fill=0)
    return big.resize(size, Image.Resampling.BOX).point(lambda v: 255 if v > 127 else 0)


def write_gif(frames):
    # start once the window has faded in, so the first frame (the still one) is not empty
    first = next(i for i, (_, opacity) in enumerate(frames) if opacity >= .99)
    frames = [im for im, _ in frames[first:] + frames[:first]]
    images, durations = [], []
    for im in frames:
        if images and ImageChops.difference(im, images[-1]).getbbox() is None:
            durations[-1] += FRAME_MS
        else:
            images.append(im)
            durations.append(FRAME_MS)
    # one palette for the whole film: 255 colours, index 255 is transparent
    sample = images[::max(1, len(images) // 24)]
    sheet = Image.new("RGB", (images[0].width, images[0].height * len(sample)))
    for i, im in enumerate(sample):
        sheet.paste(im, (0, i * im.height))
    pal = sheet.quantize(255, method=Image.Quantize.MEDIANCUT)
    colours = pal.getpalette()[:255 * 3]
    pal.putpalette(colours + [0] * (768 - len(colours)))
    outside = corners(images[0].size)
    out = []
    for im in images:
        p = im.quantize(palette=pal, dither=Image.Dither.NONE)
        p.paste(255, mask=outside)
        out.append(p)
    out[0].save(OUT, save_all=True, append_images=out[1:], duration=durations, loop=0,
                transparency=255, disposal=1, optimize=False)
    return len(out), sum(durations)


def main():
    with tempfile.TemporaryDirectory(prefix="provefinch-film-") as profile:
        chrome = Chrome(find_chrome(), profile)  # before any thread: it forks
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(DOCS)))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            frames = record(chrome, server.server_address[1])
        finally:
            chrome.close()
            server.shutdown()
    n, ms = write_gif(frames)
    print(f"Recorded {OUT.relative_to(ROOT)} · {n} frames · {ms / 1000:.1f} s · {OUT.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
