#!/usr/bin/env python3
"""Read source pages and save their main text (P3, GP-Q17).

    .venv/bin/python tools/library/fetch.py ID URL [ID URL ...]
    .venv/bin/python tools/library/fetch.py --pdf ID URL
    .venv/bin/python tools/library/fetch.py --curl ID URL [ID URL ...]

--curl downloads the page and keeps the text of its <main>, for sites that
refuse the headless browser but serve plain downloads (investor.gov). A site
whose policy refuses automated readers (BLS, the FTC) is left out, not worked
around (SECOND-ORDER.md).

A build-time tool, never part of the app: the app makes no request (GP-13).
Each page is opened in headless Chromium, because some federal sites refuse
plain downloads and some draw their text with JavaScript. The text of the
page's <main> (or <article>, or <body>) is saved to sources/ID.txt as the
browser shows it, with blank lines between blocks. A PDF is saved and turned
to text with pdftotext. Nothing about the person running it is sent: the user
agent is Playwright's own.

The saved copy is what the app quotes. Each library entry's `quote` must be in
it (scripts/library_check.py), and the date read goes in data/library.json.
"""
import html.parser
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "sources" / "raw"


def tidy(text):
    lines = [re.sub(r"[ \t ]+", " ", l).strip() for l in text.splitlines()]
    text = "\n".join(lines)
    text = re.sub(r"\n{3,}", "\n\n", text)
    return text.strip() + "\n"


def page_text(page, url):
    page.goto(url, wait_until="domcontentloaded", timeout=60000)
    page.wait_for_timeout(2500)
    for sel in ["main", "article", "[role=main]", "body"]:
        node = page.query_selector(sel)
        if node:
            text = node.inner_text()
            if len(text) > 400 or sel == "body":
                return text
    return ""


def pdf_text(url, dest):
    with tempfile.TemporaryDirectory() as d:
        pdf = pathlib.Path(d) / "source.pdf"
        subprocess.run(["curl", "-sSL", "--http1.1", "--max-time", "120", "-o", str(pdf), url], check=True)
        subprocess.run(["pdftotext", "-enc", "UTF-8", str(pdf), str(dest)], check=True)
    raw = dest.read_text(encoding="utf-8", errors="replace")
    # Join a paragraph's lines; keep blank lines between paragraphs.
    paras = [" ".join(l.strip() for l in p.splitlines() if l.strip()) for p in re.split(r"\n\s*\n", raw)]
    dest.write_text(tidy("\n\n".join(p for p in paras if p)), encoding="utf-8")


class MainText(html.parser.HTMLParser):
    """The text of <main> (or the whole body when there is none), with
    scripts, styles, navigation and forms left out and a line break after
    each block."""

    SKIP = {"script", "style", "nav", "noscript", "form", "svg", "button", "header", "footer"}
    BLOCK = {"p", "div", "li", "h1", "h2", "h3", "h4", "h5", "h6", "tr", "br", "section", "ul", "ol", "table", "dd", "dt", "blockquote"}

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.parts, self.main_parts = [], []
        self.skip = 0
        self.main = 0

    def handle_starttag(self, tag, attrs):
        if tag in self.SKIP:
            self.skip += 1
        if tag == "main" or dict(attrs).get("role") == "main":
            self.main += 1
        if tag in self.BLOCK:
            self._add("\n\n")

    def handle_endtag(self, tag):
        if tag in self.SKIP and self.skip:
            self.skip -= 1
        if tag == "main" and self.main:
            self.main -= 1
        if tag in self.BLOCK:
            self._add("\n\n")

    def handle_data(self, data):
        if not self.skip:
            self._add(data.replace("\n", " "))

    def _add(self, s):
        self.parts.append(s)
        if self.main:
            self.main_parts.append(s)

    def text(self):
        main = "".join(self.main_parts)
        return main if len(main.strip()) > 400 else "".join(self.parts)


def curl_text(url):
    raw = subprocess.run(
        ["curl", "-sSL", "--max-time", "60", "-A", "Mozilla/5.0", url],
        check=True, capture_output=True,
    ).stdout.decode("utf-8", errors="replace")
    parser = MainText()
    parser.feed(raw)
    return parser.text()


def main(argv):
    OUT.mkdir(parents=True, exist_ok=True)
    if argv[:1] == ["--curl"]:
        for sid, url in zip(argv[1::2], argv[2::2]):
            text = tidy(curl_text(url))
            (OUT / f"{sid}.txt").write_text(text, encoding="utf-8")
            print(f"{sid}: {len(text)} characters")
        return 0
    if argv[:1] == ["--pdf"]:
        pdf_text(argv[2], OUT / f"{argv[1]}.txt")
        print(f"{argv[1]}: {len((OUT / f'{argv[1]}.txt').read_text())} characters")
        return 0
    from playwright.sync_api import sync_playwright

    pairs = list(zip(argv[0::2], argv[1::2]))
    with sync_playwright() as p:
        browser = p.chromium.launch(args=["--disable-http2"])
        page = browser.new_page()
        for sid, url in pairs:
            try:
                text = tidy(page_text(page, url))
            except Exception as e:  # report and go on to the next page
                print(f"{sid}: FAILED {e}")
                continue
            (OUT / f"{sid}.txt").write_text(text, encoding="utf-8")
            print(f"{sid}: {len(text)} characters from {page.url}")
        browser.close()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
