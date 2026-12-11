"""How long a first visit takes to be ready on a phone's network (P13). Not part of check.sh.

    .venv/bin/python tests/browser/measure_load.py [dist]

Serves dist/ on this machine and loads it in Chromium with Playwright's
iPhone 15 screen, an empty cache, and the network throttled through the
DevTools protocol to the two presets Chrome's DevTools ship (Fast 3G and
Fast 4G: download, upload and round trip as below). It reports the bytes the
page fetched before it said ready (body[data-ready='true'], which waits for
every clip, R3.16) and how long that took. Three runs each; the median is
reported, first as served plain and then with text gzipped, as GitHub Pages
serves it. Only Chromium speaks the DevTools protocol, so WebKit is not
throttled here; a real phone on a real network is a person's check.
"""

import functools
import gzip
import http.server
import pathlib
import statistics
import sys
import threading

from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[2]
DIST = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT / "dist"
# Chrome DevTools' presets, in bytes per second and milliseconds.
PROFILES = {
    "Fast 3G": {"download": 1_440_000 / 8, "upload": 675_000 / 8, "latency": 562.5},
    "Fast 4G": {"download": 9_000_000 / 8, "upload": 1_500_000 / 8, "latency": 165},
}
RUNS = 3


class Handler(http.server.SimpleHTTPRequestHandler):
    """Serves dist/ quietly, gzipping text as GitHub Pages does when GZIP is on."""

    gzip = False

    def log_message(self, *args):
        pass

    def do_GET(self):
        path = pathlib.Path(self.translate_path(self.path.split("?")[0]))
        text = path.suffix in {".json", ".js", ".css", ".html", ".md", ".wasm", ".webmanifest"}
        if not (self.gzip and text and path.is_file() and "gzip" in self.headers.get("Accept-Encoding", "")):
            return super().do_GET()
        body = gzip.compress(path.read_bytes())
        self.send_response(200)
        self.send_header("Content-Type", self.guess_type(str(path)))
        self.send_header("Content-Encoding", "gzip")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def serve(zipped):
    handler = functools.partial(type("H", (Handler,), {"gzip": zipped}), directory=str(DIST))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def one(p, base, net):
    browser = p.chromium.launch()
    context = browser.new_context(**p.devices["iPhone 15"])
    page = context.new_page()
    cdp = context.new_cdp_session(page)
    cdp.send("Network.enable")
    cdp.send("Network.setCacheDisabled", {"cacheDisabled": True})
    cdp.send("Network.emulateNetworkConditions", {
        "offline": False, "latency": net["latency"],
        "downloadThroughput": net["download"], "uploadThroughput": net["upload"],
    })
    got = {"bytes": 0, "count": 0}

    def finished(e):
        got["bytes"] += int(e.get("encodedDataLength", 0))
        got["count"] += 1

    cdp.on("Network.loadingFinished", finished)
    page.goto(base + "/index.html", wait_until="commit")
    page.wait_for_selector("body[data-ready='true']", state="attached", timeout=600_000)
    ms = page.evaluate("() => performance.now()")
    shown = page.evaluate("() => performance.getEntriesByType('paint')"
                          ".filter(e => e.name === 'first-contentful-paint').map(e => e.startTime)[0] || 0")
    browser.close()
    return ms, shown, got["bytes"], got["count"]


def main():
    if not (DIST / "index.html").exists():
        sys.exit(f"{DIST} has no index.html: run scripts/build.sh first")
    with sync_playwright() as p:
        for zipped in (False, True):
            server = serve(zipped)
            base = f"http://127.0.0.1:{server.server_address[1]}"
            for name, net in PROFILES.items():
                runs = [one(p, base, net) for _ in range(RUNS)]
                ms = statistics.median(r[0] for r in runs)
                fcp = statistics.median(r[1] for r in runs)
                print(f"{name}{', text gzipped' if zipped else ''}: first paint {fcp / 1000:.1f} s, ready "
                      f"(every clip loaded) {ms / 1000:.1f} s, median of {RUNS}; "
                      f"{runs[0][2]:,} bytes in {runs[0][3]} requests")
            server.shutdown()


if __name__ == "__main__":
    main()
