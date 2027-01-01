"""Generate the provefinch hero: the animated window (five steps) and the five still windows.

Every terminal line is the real output of provefinch 0.1.0:
  provefinch init CVE-2026-114516  ->  "Seeded CVE-2026-114516 · 9 fields to fill · next: ..."
  provefinch new cve.toml --out ../case-output/CVE-2026-114516  ->  "Filed CVE-2026-114516 · 21 files · status: unverified · next: ..."
The prompt is the start of the one in "Start with your CVE"; it asks for --out ../case-output/<CVE-NAME>.
The cve.toml values are those of the shipped example examples/etherpad-CVE-2026-114516.toml.
The README headings are those of the generated README.md; the test names come from the fix commit 9c8d16d.
build_hero.py writes the result into docs/index.html.
"""
from xml.sax.saxutils import escape as e

STEPS = [  # rail word, title
    ("CVE", "Give it a CVE number"),
    ("Prompt", "Give your agent the prompt"),
    ("Evidence", "It collects the evidence"),
    ("Draft", "Your agent writes the draft"),
    ("Proof", "You prove it in a lab"),
]

INIT_CMD = "provefinch init CVE-2026-114516"
INIT_OUT = "Seeded CVE-2026-114516 · 9 fields to fill · next: give LLM-CONFIG-PROMPT.md to your agent"
PROMPT = ("Read LLM-CONFIG-PROMPT.md in full and complete cve.toml. Then create "
          "`../case-output/CVE-2026-114516/` by running `provefinch new cve.toml "
          "--out ../case-output/CVE-2026-114516`, open that folder, …")
NEW_CMD = "provefinch new cve.toml --out ../case-output/CVE-2026-114516"
NEW_OUT_A = "Filed CVE-2026-114516 · 21 files · "
NEW_OUT_B = "status: unverified"
NEW_OUT_C = " · next: read evidence/README.md and LLM-PROMPT.md"

TOML_FIXED = [("id", "CVE-2026-114516"), ("advisory", "GHSA-mc8w-wjhw-45x5")]
TOML_FILLED = [("product", "Etherpad"), ("repo", "ether/etherpad"),
               ("affected", "Etherpad 1.8.14 through 3.3.2"), ("patched", "3.3.3")]

EVIDENCE = [("advisory", "GHSA-mc8w-wjhw-45x5"), ("fix", "9c8d16d"), ("source code", ""),
            ("tests added with the fix", "")]
TESTS = ["does not disclose /etc/passwd through the ep_etherpad-lite static route",
         "does not disclose settings via /proc/self/cwd"]
CASE = "case-output/CVE-2026-114516/"
README_TITLE = "Etherpad — CVE-2026-114516: Pre-auth arbitrary file read via /static/* path traversal"
BLOCKS = [("Summary", 0), ("Affected Versions", 0), ("Root Cause", 1), ("Proof of Concept", 3)]  # heading, evidence index
LABS = [("Etherpad 3.3.2", "vulnerable", "Does it work here?"), ("Etherpad 3.3.3", "fixed", "Does it stop here?")]
LAB_CAP = "You run it. You write what happened."
PAUSE = '<button type="button" class="pause" id="pause">Pause</button>'


def idf(ids, name):
    return f' id="{name}"' if ids else ""


# two actors, two looks: you = green, square, black terminal; your agent = violet, round, chat
IC_BOT = '<svg class="ic" viewBox="0 0 11 9" width="16" height="13" aria-hidden="true" focusable="false"><path fill="currentColor" fill-rule="evenodd" d="M5 0h1v2h4v2h1v3h-1v2h-9v-2h-1v-3h1v-2h4zM3 4h2v2h-2zM6 4h2v2h-2z"/></svg>'
IC_TERM = '<svg class="ic" viewBox="0 0 11 9" width="16" height="13" aria-hidden="true" focusable="false"><path fill="currentColor" d="M0 1h2v1h1v1h1v1h1v1h-1v1h-1v1h-1v1h-2v-1h1v-1h1v-1h1v-1h-1v-1h-1v-1h-1zM6 7h5v1h-5z"/></svg>'


def who(text):
    kind = "agent" if text == "your agent" else "user"
    return f'<span class="who who-{kind}">{e(text)}</span>'


def head(name, extra=""):
    return f'<p class="ph"><span class="ph-n">{e(name)}</span>{extra}</p>'


def term(ids):
    """Your terminal: you type init."""
    return (f'<div class="pane p-term is-user"{idf(ids, "p-term")}><p class="ph">{IC_TERM}<span class="ph-n">your terminal</span></p>'
            f'<pre class="tg"><code><span class="tl"{idf(ids, "l1")}><span class="pr">$ </span><span class="ty">{e(INIT_CMD)}</span><span class="caret"></span></span>'
            f'<span class="tl out"{idf(ids, "l2")}>{e(INIT_OUT)}</span></code></pre></div>')


def agent(ids, part=None):
    """Your coding agent, as a chat. part None = all of it (film); 1 = your prompt; 2 = the command it runs (stills)."""
    body = ""
    if part in (None, 1):
        body += (f'<div class="tg"{idf(ids, "gp")}><div class="say">{who("you")}<p>{e(PROMPT)}</p></div>'
                 f'<p class="act"{idf(ids, "a1")}>Completes cve.toml</p></div>')
    if part in (None, 2):
        body += (f'<div class="tg"{idf(ids, "g2")}><p class="act">Runs a command</p>'
                 f'<pre class="run"><code><span class="tl"{idf(ids, "l3")}><span class="pr">$ </span><span class="ty">{e(NEW_CMD)}</span><span class="caret"></span></span>'
                 f'<span class="tl out"{idf(ids, "l4")}>{e(NEW_OUT_A)}<span class="unv">{e(NEW_OUT_B)}</span>{e(NEW_OUT_C)}</span></code></pre></div>')
    return (f'<div class="pane p-agent is-agent"{idf(ids, "p-agent")}><p class="ph">{IC_BOT}<span class="ph-n">your coding agent</span></p>'
            f'<div class="tgs">{body}</div><p class="ask" aria-hidden="true">Message your agent</p></div>')


def toml(ids):
    rows = []
    for k, v in TOML_FIXED:
        rows.append(f'<span class="kv"><span class="k">{k:<8}</span> = "<span class="v">{e(v)}</span>"</span>')
    for i, (k, v) in enumerate(TOML_FILLED):
        rows.append(f'<span class="kv fill"{idf(ids, f"f{i}")}><span class="k">{k:<8}</span> = "<span class="v">{e(v)}</span>"</span>')
    return (f'<div class="pane p-toml"{idf(ids, "p-toml")}>{head("cve.toml", who("your agent"))}'
            f'<pre class="toml"><code>{"".join(rows)}</code></pre></div>')


def folder(ids, tests=True):
    items = []
    for i, (k, v) in enumerate(EVIDENCE):
        val = f' <span class="ev-v">{e(v)}</span>' if v else ""
        items.append(f'<li class="ev"{idf(ids, f"e{i}")}><span class="ev-k">{e(k)}</span>{val}</li>')
    tl = ""
    if tests:
        tl = '<ul class="tn">' + "".join(f'<li{idf(ids, f"t{i}")}>{e(t)}</li>' for i, t in enumerate(TESTS)) + "</ul>"
    return (f'<div class="pane p-folder"{idf(ids, "p-folder")}>{head(CASE)}'
            f'<ul class="evs">{"".join(items)}</ul>{tl}</div>')


def doc(ids):
    blocks = []
    for i, (h, src) in enumerate(BLOCKS):
        blocks.append(f'<div class="blk"{idf(ids, f"b{i}")}><p class="blk-h"><span class="hh">## {e(h)}</span>'
                      f'<span class="src"{idf(ids, f"s{i}")}>{e(EVIDENCE[src][0].split(" ")[0])}</span></p>'
                      f'<span class="gl gl-{"ab"[i % 2]}"></span><span class="gl gl-{"cd"[i % 2]}"></span></div>')
    stamp = f'<img class="unv-stamp"{idf(ids, "stamp")} src="img/stamp-dark.svg" width="48" height="13" alt="UNVERIFIED">'
    return (f'<div class="pane p-doc"{idf(ids, "p-doc")}>{head("README.md", who("your agent") + stamp)}'
            f'<p class="doc-t">{e("# " + README_TITLE)}</p>{"".join(blocks)}</div>')


def lab(ids, i):
    name, state, q = LABS[i]
    return (f'<div class="pane p-lab p-lab{i + 1} is-user"{idf(ids, f"p-lab{i + 1}")}><p class="ph">{IC_TERM}<span class="ph-n">{e(name + " · " + state)}</span>{who("you")}</p>'
            f'<pre class="lab-b"><code><span class="tl cm"{idf(ids, f"q{i + 1}")}># {e(q)}</span>'
            f'<span class="tl"><span class="pr">$ </span><span class="caret on"></span></span></code></pre></div>')


def rail(ids):
    lis = []
    for i, (w, _) in enumerate(STEPS):
        lis.append(f'<li><button type="button" data-s="{i}"><span class="rw">{e(w)}</span>'
                   f'<span class="rf"{idf(ids, f"rf{i}")}></span></button></li>')
    return f'<ol class="rail"{idf(ids, "rail")} aria-label="The five steps">{"".join(lis)}</ol>'


def win(body, cls="", tool=""):
    """One window. tool = a control at the right of its bar (the film has Pause there)."""
    return (f'<div class="win {cls}"><div class="win-bar"><span class="dots" aria-hidden="true"><i></i><i></i><i></i></span>'
            f'<span class="win-n" aria-hidden="true">provefinch</span>{tool}</div>{body}</div>')


def bird():
    """The finch, perched on the top edge of the window."""
    return ('<picture class="bird" id="bird"><source srcset="img/bird-dark.svg" media="(prefers-color-scheme: dark)">'
            '<img src="img/bird.svg" width="30" height="30" alt=""></picture>')


def film():
    body = (f'<div class="wb" id="wb" aria-hidden="true">{term(True)}{agent(True)}{toml(True)}{folder(True)}{doc(True)}'
            f'<svg class="wires" id="links" focusable="false">'
            + "".join(f'<path id="k{i}" pathLength="1"/>' for i in range(4)) + '</svg>'
            f'{lab(True, 0)}{lab(True, 1)}<p class="lab-cap" id="lab-cap">{e(LAB_CAP)}</p></div>')
    return (f'<div class="film" id="film" hidden>'
            f'<div class="film-head"><div class="film-top">{rail(True)}</div>'
            f'<p class="film-t" id="film-t">{e(STEPS[0][1])}</p>{bird()}</div>'
            f'{win(body, "win-film", PAUSE)}</div>')


def stills():
    bodies = [
        f'<div class="wb">{term(False)}</div>',
        f'<div class="wb st2">{agent(False, 1)}{toml(False)}</div>',
        f'<div class="wb st2">{agent(False, 2)}{folder(False)}</div>',
        f'<div class="wb st3">{doc(False)}{folder(False, tests=False)}</div>',
        f'<div class="wb st4">{lab(False, 0)}{lab(False, 1)}<p class="lab-cap">{e(LAB_CAP)}</p></div>',
    ]
    lis = []
    for i, ((w, t), b) in enumerate(zip(STEPS, bodies)):
        lis.append(f'<li class="still"><p class="still-t"><span class="still-n">{i + 1} · {e(w)}</span> {e(t)}</p>{win(b)}</li>')
    return f'<ol class="stills" id="stills">{"".join(lis)}</ol>'


def html():
    return film() + "\n" + stills()
