#!/usr/bin/env python3
"""Build rust-cards.pdf, a phone-sized PDF of every deck.

One card per page, its answer on the page after it.
Needs: pip install markdown pygments, and Node with Playwright (Chromium).
Usage: python3 build_pdf.py
"""
import pathlib
import re
import subprocess
import sys

import markdown
from pygments.formatters import HtmlFormatter

HERE = pathlib.Path(__file__).resolve().parent
OUT_HTML = HERE / "rust-cards.html"
OUT_PDF = HERE / "rust-cards.pdf"

CSS = """
@page { size: 100mm 200mm; margin: 7mm 6mm 8mm 6mm; }
* { box-sizing: border-box; }
html { -webkit-print-color-adjust: exact; print-color-adjust: exact; }
body { font-family: Inter, 'DejaVu Sans', sans-serif; font-size: 10.4pt;
       line-height: 1.42; color: #1d1d1f; margin: 0; }
code, pre { font-variant-ligatures: none; font-family: 'JetBrains Mono', 'DejaVu Sans Mono', monospace; }
p code, li code, td code, h2 code, summary code {
  font-size: 0.88em; background: #f1ece6; padding: 0.05em 0.3em; border-radius: 3px; }
pre { font-size: 7.3pt; line-height: 1.38; background: #fbf8f4; border: 1px solid #e6ded4;
      border-left: 3px solid #b7410e; border-radius: 4px; padding: 2.2mm 2.5mm;
      white-space: pre-wrap; word-break: break-word; margin: 2.5mm 0; break-inside: avoid; }
pre code { background: none; padding: 0; font-size: 1em; }
h1 { break-before: page; font-size: 20pt; line-height: 1.15; color: #b7410e;
     margin: 30mm 0 4mm; }
h1 + p { color: #6e6e73; font-size: 10pt; }
h2 { break-before: page; font-size: 13pt; line-height: 1.25; margin: 0 0 3mm;
     padding-bottom: 2mm; border-bottom: 2px solid #b7410e; }
p { margin: 0 0 2.4mm; }
strong { color: #8a2f08; }
hr { display: none; }
table { border-collapse: collapse; font-size: 8.4pt; margin: 2mm 0; width: 100%; }
td, th { border-bottom: 1px solid #e6ded4; padding: 1.2mm 1mm; text-align: left; vertical-align: top; }
a { color: #b7410e; text-decoration: none; }
.answer { break-before: page; margin-top: 0; border: 1px solid #c9dccb; background: #f2f8f2;
          border-radius: 5px; padding: 2.5mm 3mm 0.5mm; break-inside: avoid; }
.answer::before { content: "Card " attr(data-card) " · Answer"; display: block; font-weight: 700; color: #2d6a3a;
                  font-size: 8.5pt; text-transform: uppercase; letter-spacing: 0.06em;
                  margin-bottom: 1.2mm; }
.answer pre { border-left-color: #2d6a3a; background: #fff; }
.cover { text-align: left; padding-top: 34mm; }
.cover .t { font-size: 26pt; font-weight: 800; color: #b7410e; line-height: 1.05; }
.cover .s { font-size: 11pt; color: #6e6e73; margin-top: 3mm; }
.toc { break-before: page; }
.toc h3 { font-size: 12pt; margin: 0 0 3mm; }
.toc ol { padding-left: 5mm; margin: 0 0 3mm; }
.toc li { margin: 0.6mm 0; }
.toc .deck { font-weight: 700; margin-top: 3mm; }
.ln { display: block; }
.howto { font-size: 9pt; color: #3a3a3c; margin-top: 10mm; }
"""


def deck_files():
    return sorted(p for p in HERE.glob("[0-9][0-9]_*.md"))


MAX_CODE = 50  # characters that fit on one line of a phone page


def hoist_comments(md_text):
    """Move a trailing `// comment` (or `# comment` in text blocks) onto its own
    line above the code when the line is too wide for a phone page."""
    out, fence = [], None
    for line in md_text.split("\n"):
        if line.startswith("```"):
            fence = None if fence else (line[3:] or "text")
            out.append(line)
            continue
        if fence and len(line) > MAX_CODE:
            marker = "//" if fence == "rust" else "#"
            m = re.match(r"^(\s*)(\S.*?)\s{2,}(" + re.escape(marker) + r" .*)$", line)
            if m:
                indent, code, comment = m.groups()
                out.append(indent + comment)
                out.append(indent + code)
                continue
        out.append(line)
    return "\n".join(out)


def to_html(md_text):
    md_text = hoist_comments(md_text)
    # Answers: turn <details> folds into an always-visible answer box.
    md_text = re.sub(
        r'<details data-card="(\d+)"><summary>Answer</summary>',
        r'<div class="answer" data-card="\1" markdown="1">',
        md_text,
    ).replace("</details>", "</div>")
    # The "Goes with Step N of PROGRAM.md" line points into the repo: keep it plain.
    return markdown.markdown(
        md_text,
        extensions=["fenced_code", "codehilite", "tables", "md_in_html"],
        extension_configs={"codehilite": {"guess_lang": False, "css_class": "hl"}},
    )


def hanging_indent(html):
    """Wrap each code line in a block span so a line too long for the page
    wraps with an indent instead of restarting at the left edge."""
    def fix(m):
        lines = m.group(2).split("\n")
        if lines and lines[-1] == "":
            lines.pop()
        out = []
        for line in lines:
            text = re.sub(r"<[^>]+>", "", line)
            ind = len(text) - len(text.lstrip(" ")) + 2
            out.append(f'<span class="ln" style="padding-left:{ind}ch;text-indent:-{ind}ch">{line or "&#8203;"}</span>')
        return m.group(1) + "".join(out) + "</code>"
    return re.sub(r"(<pre><span></span><code>|<pre><code[^>]*>)(.*?)</code>", fix, html, flags=re.S)


def build():
    decks = deck_files()
    toc, body = [], []
    for i, path in enumerate(decks):
        text = path.read_text(encoding="utf-8")
        deck_id = f"deck{i}"
        title = re.search(r"^# (.+)$", text, re.M).group(1)
        text = re.sub(r"^# (.+)$", lambda m: f'# {m.group(1)} {{#{deck_id}}}', text, count=1, flags=re.M)
        cards = re.findall(r"^## (Card (\d+): .+)$", text, re.M)
        parts = re.split(r"(?m)^(?=## Card )", text)
        text = "".join(
            part.replace("<details>", f'<details data-card="{re.match(r"## Card (\d+)", part).group(1)}">')
            if part.startswith("## Card") else part
            for part in parts
        )
        for full, n in cards:
            text = text.replace(f"## {full}\n", f'<h2 id="c{n}" markdown="1">{full}</h2>\n', 1)
        toc.append(f'<div class="deck"><a href="#{deck_id}">{title}</a></div><ol start="{cards[0][1]}">')
        for full, n in cards:
            name = full.split(": ", 1)[1]
            toc.append(f'<li><a href="#c{n}">{markdown.markdown(name)[3:-4]}</a></li>')
        toc.append("</ol>")
        body.append(hanging_indent(to_html(text)))

    n_cards = sum(len(re.findall(r"^## Card", p.read_text(), re.M)) for p in decks)
    pyg = HtmlFormatter(style="friendly").get_style_defs(".hl")
    html = f"""<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">
<title>Rust microlearning cards</title><style>{CSS}{pyg}
.hl {{ background: none; }} .hl pre {{ background: #fbf8f4; }}</style></head><body>
<section class="cover"><div class="t">Rust<br>microlearning<br>cards</div>
<div class="s">{n_cards} one-minute cards for a Scala developer</div>
<p class="howto">Each card: the idea, a Scala lens, a tiny program and a check question.
Answer it in your head, then swipe to the next page for the answer.
Snippets marked ❌ are meant not to compile: they show you the error.</p></section>
<section class="toc"><h3>Contents</h3>{''.join(toc)}</section>
{''.join(body)}
</body></html>"""
    # Anchor ids on h1 from attr_list-style syntax aren't parsed without attr_list; fix up.
    html = re.sub(r"<h1>(.+?) \{#(deck\d+)\}</h1>", r'<h1 id="\2">\1</h1>', html)
    OUT_HTML.write_text(html, encoding="utf-8")

    js = f"""
const {{ chromium }} = require('playwright');
(async () => {{
  const b = await chromium.launch();
  const p = await b.newPage();
  await p.goto('file://{OUT_HTML}');
  await p.pdf({{ path: '{OUT_PDF}', preferCSSPageSize: true, printBackground: true, tagged: true, outline: true }});
  await b.close();
}})();
"""
    subprocess.run(["node", "-e", js], check=True)
    OUT_HTML.unlink()
    print(f"wrote {OUT_PDF} ({n_cards} cards)")


if __name__ == "__main__":
    sys.exit(build())
