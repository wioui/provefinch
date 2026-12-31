#!/usr/bin/env python3
"""Rebuild the hero of the landing page: write hero_gen.py's markup into docs/index.html,
between <!--HERO--> and <!--/HERO-->.

    python3 tools/site/build_hero.py
"""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
import hero_gen

PAGE = Path(__file__).resolve().parents[2] / "docs" / "index.html"
START, END = "<!--HERO-->", "<!--/HERO-->"

page = PAGE.read_text(encoding="utf-8")
i, j = page.index(START) + len(START), page.index(END)
PAGE.write_text(page[:i] + "\n" + hero_gen.html() + "\n" + page[j:], encoding="utf-8")
print(f"Built the hero in {PAGE.name}")
