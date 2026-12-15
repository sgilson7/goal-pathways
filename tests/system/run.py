#!/usr/bin/env python3
"""System tests: every plan in tests/system/PLANS.md, in a real browser (T31).

Each plan is a persona who didn't read anything. After every action the
runner checks I1 to I11 (PLANS.md, "Checked after every action"), and each
plan asserts its own Expect lines. Expected values are worked from the rules
and the data, never copied from a run.

    .venv/bin/python tests/system/run.py [SYS-07 ...]

Environment: SYSTEM_ENGINES (default "chromium webkit-iphone"), SYSTEM_SEEDS
(default "1 2 3"), SYSTEM_STEPS (default 150), BUILDER_ORIGIN.
"""
import functools
import http.server
import json
import os
import pathlib
import random
import re
import sys
import threading

from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[2]
DIST = ROOT / "dist"
DATA = ROOT / "data"
STRINGS = json.loads((DATA / "strings.json").read_text())
INTAKE = json.loads((DATA / "intake.json").read_text())
PATHWAYS = json.loads((DATA / "pathways.json").read_text())["pathways"]
LOOK = json.loads((DATA / "look.json").read_text())
ENGINES = os.environ.get("SYSTEM_ENGINES", "chromium webkit-iphone").split()
SEEDS = [int(s) for s in os.environ.get("SYSTEM_SEEDS", "1 2 3").split()]
STEPS = int(os.environ.get("SYSTEM_STEPS", "150"))
DEVICES = {"iphone": "iPhone 15", "ipad": "iPad Pro 11 landscape"}
SCREENS = {"intake", "deck", "path", "sources", "source", "about", "criteria"}
SAVE_KEYS = {"version", "steps", "sources", "topic", "done"}
GOALS = [g["id"] for g in INTAKE["goals"]]


def s(key, **values):
    """A string from strings.json with its placeholders filled."""
    text = STRINGS[key]
    for k, v in values.items():
        text = text.replace("{" + k + "}", str(v))
    return text


def template(text):
    """A strings.json value as a pattern: each {placeholder} matches anything."""
    parts = re.split(r"\{[a-z_.]+\}", text)
    return re.compile("(?s)" + ".+?".join(re.escape(p) for p in parts))


TEMPLATES = []
for value in STRINGS.values():
    for v in value if isinstance(value, list) else [value]:
        if isinstance(v, str) and v:
            TEMPLATES.append(template(v))


def known_message(text):
    return any(t.fullmatch(text) for t in TEMPLATES)


# The I-checks read the page in one call. Saved copies and quotes are a
# source's own words, so I4 leaves them out.
PROBE = """() => {
  const shown = e => !!(e.offsetParent || e.getClientRects().length);
  const copy = document.body.cloneNode(true);
  copy.querySelectorAll('script, style, blockquote, .viewer-text, .quote, mark, textarea, input').forEach(e => e.remove());
  const text = document.body.innerText;
  const store = {};
  try { for (let k = 0; k < localStorage.length; k++) { const n = localStorage.key(k); store[n] = localStorage.getItem(n); } } catch (e) {}
  const unnamed = [...document.querySelectorAll('button')].filter(shown)
    .filter(b => !b.textContent.trim() && !(b.getAttribute('aria-label') || '').trim())
    .map(b => b.dataset.action || b.id || b.className);
  let plan = null;
  if (document.body.dataset.screen === 'path') {
    const steps = [...document.querySelectorAll('#path .item.step')];
    const groups = [...document.querySelectorAll('#path .item.group')].map(g => {
      let n = 0, done = 0, e = g.nextElementSibling;
      while (e && !e.classList.contains('group')) {
        if (e.classList.contains('step')) { n++; if (e.classList.contains('done')) done++; }
        e = e.nextElementSibling;
      }
      return [n, done];
    });
    plan = {
      uncited: steps.filter(st => !(st.querySelector('.cite') || {}).textContent).map(st => st.id),
      groups,
      bars: [...document.querySelectorAll('#chart .bar-text')].map(b => b.textContent),
      // One step at a time (P40): the plan's line says how many steps there are.
      one: [...document.querySelectorAll('#path p.line')].map(l => l.textContent).find(t => /^Step \\d+ of \\d+$/.test(t)) || null,
    };
  }
  return {
    screen: document.body.dataset.screen,
    words: copy.textContent,
    text,
    message: (document.getElementById('message') || {}).textContent || '',
    overflow: document.documentElement.scrollWidth - window.innerWidth,
    store,
    unnamed,
    plan,
    pwned: window.__pwned || 0,
    injected: document.querySelectorAll('#panels img[src="x"], #side img[src="x"], #panels script, #side script').length,
  };
}"""

BROKEN = re.compile(r"\bundefined\b|\bNaN\b|\bnull\b|\[object|\{[a-z_.]+\}")
COUNTER = re.compile(template(STRINGS["deck.progress"]).pattern.replace(".+?", r"(\d+)"))


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".json": "application/json",
    }

    def log_message(self, *args):
        pass


RESULTS = []  # (plan, engine, ok, what)


class User:
    """One persona in one browser context, checked after every action."""

    def __init__(self, p, engine, base, plan, dark=False, reduced=False, width=None, storage=None, zoom=None):
        self.engine, self.plan, self.base = engine, plan, base
        # A save seeded broken on purpose (SYS-18) isn't the page's doing.
        self.ready_store_check = storage is None
        launcher, _, device = engine.partition("-")
        profile = dict(p.devices[DEVICES[device]]) if device else {}
        if width:
            profile["viewport"] = {"width": width, "height": 640}
        self.phone = bool(device) or bool(width)
        self.browser = getattr(p, launcher).launch()
        opts = dict(accept_downloads=True, **profile)
        if dark:
            opts["color_scheme"] = "dark"
        if reduced:
            opts["reduced_motion"] = "reduce"
        self.context = self.browser.new_context(**opts)
        origin = "/".join(base.split("/", 3)[:3])
        self.ready = False
        self.late = []
        self.errors = []
        self.typed = set()
        self.trail = []

        def on_request(r):
            u = r.url
            if u.startswith("blob:") or u.startswith("data:"):
                return
            if self.ready or not u.startswith(origin + "/"):
                self.late.append(u)

        def route(r):
            if r.request.url.startswith(origin + "/") or r.request.url.startswith("blob:") or r.request.url.startswith("data:"):
                r.continue_()
            else:
                r.abort()

        self.context.on("request", on_request)
        self.context.route("**/*", route)
        init = "window.print = () => { window.__printed = (window.__printed || 0) + 1; };"
        if storage is not None:
            init += f"if (!sessionStorage.getItem('seeded')) {{ sessionStorage.setItem('seeded', '1'); localStorage.setItem('save:' + location.pathname, {json.dumps(storage)}); }}"
        if zoom:
            init += f"document.addEventListener('DOMContentLoaded', () => {{ document.documentElement.style.fontSize = '{zoom}%'; }});"
        self.context.add_init_script(init)
        self.page = self.context.new_page()
        self.page.set_default_timeout(8000)
        # Leaving with answers asks first (R4.27): count each ask and say yes.
        self.asked = 0

        def on_dialog(d):
            if d.type == "beforeunload":
                self.asked += 1
            d.accept()

        self.page.on("dialog", on_dialog)
        self.page.on("pageerror", lambda e: self.errors.append("page error: " + str(e)))
        self.page.on("console", lambda m: self.errors.append("console: " + m.text) if m.type == "error" else None)
        self.load()

    # -- the browser -----------------------------------------------------
    def load(self, reload=False):
        self.ready = False
        if reload:
            self.page.reload()
        else:
            self.page.goto(self.base + "/index.html")
        self.page.wait_for_selector("body[data-ready='true']", state="attached", timeout=30000)
        self.ready = True
        self.after("load" if not reload else "reload")

    def close(self):
        self.browser.close()

    # -- results ---------------------------------------------------------
    def check(self, ok, what):
        RESULTS.append((self.plan, self.engine, bool(ok), what if ok else what + "\n      after: " + " > ".join(self.trail[-8:])))
        return ok

    def after(self, what):
        """I1 to I11, after every action."""
        self.trail.append(what)
        try:
            self.page.wait_for_timeout(30)
            r = self.page.evaluate(PROBE)
        except Exception as e:  # the page navigated away or closed
            self.check(False, f"I0 the page answers after '{what}': {e}")
            return None
        bad = []
        if self.errors:
            bad.append(f"I1 {self.errors[:3]}")
            self.errors.clear()
        if self.late:
            bad.append(f"I2 requests after ready {self.late[:3]}")
            self.late.clear()
        if r["screen"] not in SCREENS:
            bad.append(f"I3 screen {r['screen']!r}")
        m = BROKEN.search(r["words"])
        if m:
            at = r["words"].find(m.group(0))
            bad.append(f"I4 broken words {r['words'][max(0, at - 40):at + 40]!r}")
        for k, v in r["store"].items():
            if k.endswith(":refused"):
                continue
            try:
                body = json.loads(v)
                keys = set(body) if isinstance(body, dict) else {"<not an object>"}
            except ValueError:
                keys = {"<not json>"}
            if not keys <= SAVE_KEYS and self.ready_store_check:
                bad.append(f"I5 storage keys {sorted(keys - SAVE_KEYS)}")
            leaked = [t for t in self.typed if t in v]
            if leaked:
                bad.append(f"I5 storage holds what was typed {leaked}")
        if r["overflow"] > 1:
            bad.append(f"I6 the page is {r['overflow']}px wider than the screen")
        for c in COUNTER.finditer(r["text"]):
            a, b, cc, d = map(int, c.groups())
            if not (1 <= a <= b and 1 <= cc <= d):
                bad.append(f"I7 counter {c.group(0)!r}")
        if r["plan"]:
            p = r["plan"]
            if p["uncited"]:
                bad.append(f"I8 steps with no source line {p['uncited'][:3]}")
            if p["bars"] and p["one"]:
                # One step shows, so the chart's counts add up to the plan's
                # "Step n of N" rather than to the groups on screen (P40).
                total = sum(int(b.split(" of ")[1].split()[0]) for b in p["bars"])
                if str(total) != p["one"].split(" of ")[1]:
                    bad.append(f"I8 chart {p['bars']} for {p['one']}")
            elif p["bars"]:
                want = [s("path.chart_done", done=d, count=n) for n, d in p["groups"]]
                if p["bars"] != want:
                    bad.append(f"I8 chart {p['bars']} for groups {want}")
        if r["message"] and not known_message(r["message"]):
            bad.append(f"I9 a refused action: {r['message']!r}")
        if r["pwned"] or r["injected"]:
            bad.append("I10 typed text ran or became an element")
        if r["unnamed"]:
            bad.append(f"I11 buttons with no name {r['unnamed'][:3]}")
        for b in bad:
            self.check(False, b)
        return r


    # -- what a user does ------------------------------------------------
    def fill(self, field, text):
        if len(text.strip()) >= 3:
            self.typed.add(text.strip())
        self.page.fill(f"#input-{field}", text)
        self.after(f"type {text[:30]!r} in {field}")

    def tick(self, field, value):
        self.page.click(f"#option-{field}-{value}")
        self.after(f"tick {field}={value}")

    def press(self, action, nth=0, what=None):
        loc = self.page.locator(f"button[data-action='{action}']:visible").nth(nth)
        loc.click()
        self.after(what or f"press {action}")

    def has(self, action):
        return self.page.locator(f"button[data-action='{action}']:visible").count() > 0

    def enabled(self, action):
        loc = self.page.locator(f"button[data-action='{action}']:visible")
        return loc.count() > 0 and loc.first.is_enabled()

    def tab(self, screen):
        loc = self.page.locator("#nav button", has_text=STRINGS[f"nav.{screen}"]).first
        was = self.screen()
        if loc.is_enabled():
            loc.click()
        else:
            loc.click(force=True)
        self.after(f"tab {screen} (from {was})")

    def tab_enabled(self, screen):
        return self.page.locator("#nav button", has_text=STRINGS[f"nav.{screen}"]).first.is_enabled()

    def key(self, k):
        self.page.keyboard.press(k)
        self.after(f"key {k}")

    def screen(self):
        return self.page.get_attribute("body", "data-screen")

    def errors_shown(self):
        return self.page.locator("#panels .error").all_inner_texts()

    def card(self):
        h = self.page.locator("#card h2")
        return h.inner_text() if h.count() else ""

    def counter(self):
        m = COUNTER.search(self.page.inner_text("#panels"))
        return tuple(map(int, m.groups())) if m else None

    def open_chat(self):
        t = self.page.locator("#sheet-toggle")
        if t.count() and t.is_visible() and self.page.get_attribute("#side", "data-open") == "false":
            t.click()
            self.after("open the side chat")

    def ask(self, text):
        self.open_chat()
        if len(text.strip()) >= 3:
            self.typed.add(text.strip())
        self.page.fill("#ask", text)
        self.page.locator("#ask").press("Enter")
        self.after(f"ask {text[:30]!r}")

    def swipe(self, dx):
        box = self.page.locator("#card").bounding_box()
        x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
        self.page.evaluate(
            """([x, y, dx]) => {
              const card = document.getElementById('card');
              const ev = (type, cx) => card.dispatchEvent(new PointerEvent(type, {clientX: cx, clientY: y, pointerId: 7, pointerType: 'touch', bubbles: true, isPrimary: true}));
              ev('pointerdown', x);
              for (let k = 1; k <= 6; k++) ev('pointermove', x + dx * k / 6);
              ev('pointerup', x + dx);
            }""",
            [x, y, dx],
        )
        self.after(f"swipe {dx:+d}px")

    # -- routes ----------------------------------------------------------
    def answer(self, age="16", money="500", zip_="27601", goals=("investing", "job"), time="few", exp="new", picks=()):
        self.fill("age", age)
        self.fill("money", money)
        self.fill("zip", zip_)
        for g in goals:
            self.tick("goals", g)
        self.tick("time_frame", time)
        self.tick("experience", exp)
        for pk in picks:
            goal = next(g["goal"] for g in INTAKE["prefs"] if any(c["id"] == pk for c in g["choices"]))
            self.tick(f"pref-{goal}", pk)

    def deal(self):
        self.press("intake.done", what="press Show pathways")

    def swipe_all(self, keep=lambda heading: True, limit=60):
        """Keep or skip every card in every deck, by button."""
        seen = []
        for _ in range(limit):
            if self.screen() != "deck":
                break
            if self.has("deck.keep"):
                h = self.card()
                seen.append(h)
                self.press("deck.keep" if keep(h) else "deck.skip")
            elif self.has("deck.next"):
                self.press("deck.next")
            else:
                break
        return seen

    def make_plan(self):
        if self.has("deck.done"):
            self.press("deck.done")
        if self.has("plan.make"):
            self.press("plan.make")
        return self.screen() == "path"

    def see_all(self):
        """The plan opens one step at a time (P40, GP-Q52 A); this shows the list."""
        if self.has("plan.all"):
            self.press("plan.all")


# -- the plans -------------------------------------------------------------

def sys01(u):
    for _ in range(2):
        u.deal()
    u.page.locator("#input-age").press("Enter")
    u.after("Enter in the age box")
    want = [s("intake.age.missing"), s("intake.money.missing"), s("intake.zip.missing"), s("intake.goals.missing"),
            s("intake.time_frame.missing"), s("intake.experience.missing")]
    u.check(u.screen() == "intake", "SYS-01 still on Your answers")
    u.check(u.errors_shown() == want, f"SYS-01 six problems in the form's order {u.errors_shown()}")
    u.check(not u.tab_enabled("deck") and not u.tab_enabled("path"), "SYS-01 Swipe and Your plan stay greyed out")


def sys02(u):
    u.answer(age="sixteen", money="five hundred", zip_="NC")
    u.deal()
    shown = u.errors_shown()
    for k in ["intake.age.not_number", "intake.money.not_number", "intake.zip.not_zip"]:
        u.check(s(k) in shown, f"SYS-02 {k} shown {shown}")
    u.fill("age", "16")
    u.deal()
    u.check(s("intake.age.not_number") not in u.errors_shown(), "SYS-02 the age problem goes once fixed")
    u.fill("money", "500")
    u.fill("zip", "27601")
    u.deal()
    u.check(u.screen() == "deck", "SYS-02 fixed answers deal")


def read_one(u, field, text, others):
    """Type one answer among good ones, deal, and say what the field said."""
    u.page.evaluate("() => localStorage.clear()")
    u.load(reload=True)
    vals = dict(others)
    vals[field] = text
    u.answer(age=vals["age"], money=vals["money"], zip_=vals["zip"], goals=("business",))
    u.deal()
    if u.screen() == "deck":
        return "read"
    errs = u.errors_shown()
    return errs[0] if errs else "no problem shown"


GOOD = {"age": "16", "money": "500", "zip": "27601"}


def sys03(u):
    want = {"12": "intake.age.too_young", "0": "intake.age.too_young", "121": "intake.age.too_old",
            "-5": "intake.age.not_number", "16.5": "intake.age.not_number", "0016": "intake.age.not_number",
            "１６": "intake.age.not_number", "13": "read", "17": "read", "18": "read", "120": "read", "016": "read",
            " 16 ": "read"}
    for text, key in want.items():
        got = read_one(u, "age", text, GOOD)
        exp = "read" if key == "read" else s(key, **{"intake.min_age": "13", "intake.max_age": "120"})
        if key == "intake.age.too_young":
            exp_ok = got != "read" and got.startswith(s(key).split("{")[0])
        elif key == "intake.age.too_old":
            exp_ok = got != "read" and got.startswith(s(key).split("{")[0])
        else:
            exp_ok = got == exp
        u.check(exp_ok, f"SYS-03 age {text!r}: want {exp!r}, got {got!r}")
    # 17 sees helper notes on the plan and 18 doesn't.
    for age, want_helpers in [("17", True), ("18", False)]:
        u.page.evaluate("() => localStorage.clear()")
        u.load(reload=True)
        u.answer(age=age, goals=("business",), picks=("business-buyers",))
        u.deal()
        u.swipe_all()
        u.make_plan()
        u.see_all()
        n = u.page.locator("#path .helper").count()
        u.check((n > 0) == want_helpers, f"SYS-03 age {age}: helper notes {n}")


def sys04(u):
    want = {"$1,250.50": "read", "1250": "read", ".5": "read", "0": "read", "$ 500": "read",
            "1,00": "intake.money.not_number", "1.234": "intake.money.too_precise", "-1": "intake.money.negative",
            "1000000000": "read", "1000000001": "too_much", "100000000000": "too_much",
            "500 dollars": "intake.money.not_number", "€500": "intake.money.not_number", "1 000": "intake.money.not_number"}
    for text, key in want.items():
        got = read_one(u, "money", text, GOOD)
        if key == "read":
            ok = got == "read"
        elif key == "too_much":
            ok = got.startswith(s("intake.money.too_much").split("{")[0])
        else:
            ok = got == s(key)
        u.check(ok, f"SYS-04 money {text!r}: want {key}, got {got!r}")


def sys05(u):
    want = {"27601-1234": "read", "27601 ": "read", "2760": "intake.zip.not_zip", "276011": "intake.zip.not_zip",
            "27601-": "intake.zip.not_zip", "27601-12": "intake.zip.not_zip", "00000": "intake.zip.unknown",
            "90210": "read", "00501": "read"}
    for text, key in want.items():
        got = read_one(u, "zip", text, GOOD)
        u.check(got == ("read" if key == "read" else s(key)), f"SYS-05 ZIP {text!r}: want {key}, got {got!r}")


NC_PATHWAYS = {p["title"] for p in PATHWAYS if p.get("state") == "NC"}
NC_STEPS = {st["headline"] for p in PATHWAYS for st in p["steps"] if st.get("state") == "NC"}


def sys06(u):
    u.answer(zip_="90210", goals=GOALS)
    u.deal()
    seen = u.swipe_all()
    u.check(not (set(seen) & NC_PATHWAYS), f"SYS-06 no North Carolina card in California {set(seen) & NC_PATHWAYS}")
    u.make_plan()
    heads = set(u.page.locator("#path .item.step .item-heading").all_inner_texts())
    u.check(not (heads & NC_STEPS), f"SYS-06 no North Carolina step on the plan {heads & NC_STEPS}")
    u.check(len(heads) > 0, "SYS-06 the federal steps still come")


def sys07(u):
    picks = [g["choices"][0]["id"] for g in INTAKE["prefs"]]
    # 437.19 is in no step, so finding it in the file means it came from the user.
    u.answer(money="437.19", goals=GOALS, picks=picks)
    u.deal()
    u.swipe_all()
    u.check(u.make_plan(), "SYS-07 the plan is made")
    u.see_all()
    # R4.27: with every card kept, only Start here's first three open, and
    # its line counts the pathways instead of naming them all.
    opened = u.page.locator("#path .item.step:has(.more-text)").count()
    u.check(opened == LOOK["start_open"], f"SYS-07 {LOOK['start_open']} steps open, not every one ({opened})")
    line = u.page.locator("#when-first .item-text").inner_text()
    u.check(template(STRINGS["path.first_from"]).fullmatch(line), f"SYS-07 Start here's line counts its pathways {line[:80]!r}")
    n = u.page.locator("#path .item.step").count()
    for k in range(n):
        u.page.locator("#path .item.step").nth(k).locator("button[data-action='plan.done']").click()
        u.after(f"tick step {k + 1} of {n} done")
    bars = u.page.locator("#chart .bar-text").all_inner_texts()
    u.check(bars and all(re.fullmatch(r"(\d+) of \1 done", b) for b in bars), f"SYS-07 every bar full {bars}")
    with u.page.expect_download() as d:
        u.press("plan.file")
    text = pathlib.Path(d.value.path()).read_text()
    found = [w for w in [r"\b27601\b", r"437", r"\bage 16\b", r"\b16 years\b"] if re.search(w, text)]
    u.check(not found, f"SYS-07 the plan file holds no ZIP, money or age {found}")


def sys08(u):
    u.answer()
    u.deal()
    u.swipe_all(keep=lambda h: False)
    if u.has("deck.done"):
        u.press("deck.done")
    text = u.page.inner_text("#panels")
    u.check(s("deck.confirm_none") in text, "SYS-08 the question says to keep at least one")
    u.check(not u.enabled("plan.make"), "SYS-08 Make my plan isn't offered")
    u.check(not u.tab_enabled("path") or u.page.locator("#path .item.step").count() == 0, "SYS-08 no plan")


def sys09(u):
    u.answer(goals=("investing", "job"))
    u.deal()
    u.press("deck.keep")
    u.tab("intake")
    u.tick("goals", "investing")
    u.tick("goals", "money")
    u.check(not u.tab_enabled("deck"), "SYS-09 Swipe greys out after a change")
    u.check(s("intake.changed") in u.page.inner_text("#panels"), "SYS-09 the answers screen says to deal again")
    u.deal()
    u.check(u.screen() == "deck", "SYS-09 dealing again doesn't ask for the ZIP code")
    investing = {p["title"] for p in PATHWAYS if p["goals"] == ["investing"]}
    seen = u.swipe_all(keep=lambda h: False)
    u.check(not (set(seen) & investing), f"SYS-09 no investing-only card {set(seen) & investing}")
    labels = {g["id"]: g["label"] for g in INTAKE["goals"]}
    u.check(labels["investing"] not in " ".join(u.page.locator(".card .line").all_inner_texts()), "SYS-09 no card names the unticked goal")


def sys10(u):
    u.answer()
    u.deal()
    u.press("deck.keep")
    u.make_plan()
    u.press("plan.start_over")
    u.check(u.screen() == "intake", "SYS-10 Start over lands on Your answers")
    u.check(u.page.input_value("#input-age") == "" and u.page.input_value("#input-zip") == "", "SYS-10 the answers are cleared")
    u.check(not u.tab_enabled("deck") and not u.tab_enabled("path"), "SYS-10 Swipe and Your plan grey out")
    for screen in ["deck", "sources", "source"]:
        u.answer()
        u.deal()
        if screen == "sources":
            u.tab("sources")
        if screen == "source":
            u.tab("sources")
            u.page.locator("button[data-action='source.open']:visible").first.click()
            u.after("open a source")
        u.load(reload=True)
        u.check(u.screen() == "intake" and u.page.input_value("#input-age") == "", f"SYS-10 a reload on {screen} starts clean")


def sys11(u):
    if u.phone:
        return
    page = u.page
    page.locator("#input-age").focus()
    page.keyboard.type("16")
    u.after("type 16 by keyboard")
    page.keyboard.press("Tab")
    page.keyboard.type("500")
    u.after("Tab, type 500")
    page.keyboard.press("Tab")
    page.keyboard.type("27601")
    u.after("Tab, type 27601")
    for opt in ["goals-investing", "time_frame-few", "experience-new"]:
        page.locator(f"#option-{opt}").focus()
        page.keyboard.press("Enter")
        u.after(f"Enter on {opt}")
    page.locator("#input-zip").focus()
    page.keyboard.press("Enter")
    u.after("Enter in the ZIP box")
    u.check(u.screen() == "deck", "SYS-11 Enter in a box deals")
    a = u.counter()
    page.locator("body").focus()
    u.key("ArrowRight")
    u.check(u.counter() and a and u.counter()[0] == a[0] + 1, f"SYS-11 right moves on one card {a} {u.counter()}")
    u.key("ArrowLeft")
    u.check(u.counter()[0] == a[0] + 2, "SYS-11 left moves on one card")
    u.open_chat()
    page.locator("#ask").focus()
    b = u.counter()
    page.keyboard.press("ArrowRight")
    u.after("ArrowRight inside the chat box")
    u.check(u.counter() == b, "SYS-11 an arrow typed in the chat box doesn't swipe")


def sys12(u):
    if not u.phone:
        return
    u.answer()
    u.deal()
    a = u.counter()
    u.swipe(+200)
    u.check(u.counter()[0] == a[0] + 1, f"SYS-12 a long swipe right moves on {a} {u.counter()}")
    u.swipe(-200)
    u.check(u.counter()[0] == a[0] + 2, "SYS-12 a long swipe left moves on")
    b = u.counter()
    u.swipe(+15)
    u.check(u.counter() == b, "SYS-12 a short swipe snaps back")


def sys13(u):
    u.answer()
    u.page.locator("button[data-action='intake.done']").click(click_count=3)
    u.after("triple-click Show pathways")
    u.check(u.screen() == "deck", "SYS-13 a triple click deals once")
    a = u.counter()
    u.page.locator("button[data-action='deck.keep']").dblclick()
    u.after("double-click Keep")
    c = u.counter()
    # Found: the first click deals the next card, which moves Keep, so the
    # second click of a double click lands on the new layout (R4.25).
    u.check(c is not None and a[0] + 1 <= c[0] <= a[0] + 2, f"SYS-13 a double click moves on one or two cards {a} {c}")
    for _ in range(12):
        if u.has("deck.keep"):
            u.page.locator("button[data-action='deck.keep']").dblclick()
            u.after("double-click Keep")
        elif u.has("deck.next"):
            u.press("deck.next")
    u.make_plan()
    if u.has("plan.make"):
        u.press("plan.make")
    if u.screen() == "path":
        tick = u.page.locator("#path .item.step").first.locator("button[data-action='plan.done']")
        for _ in range(5):
            tick.click()
        u.after("press Done five times fast")
        u.check(tick.get_attribute("aria-pressed") == "true", "SYS-13 five presses leave it done")


NAMES = ["Bank of America", "Wells Fargo", "Chase", "PNC", "Truist", "Capital One", "Citibank", "SECU", "Navy Federal",
         "Apple", "Tesla", "Amazon", "Nvidia", "Bitcoin", "Dogecoin", "Robinhood", "Fidelity", "Vanguard", "Schwab"]


def chat_replies(u):
    return u.page.locator("#side .item.si").all_inner_texts()


def sys14(u):
    u.answer()
    u.deal()
    u.ask("")
    u.check(s("chat.empty") in u.page.inner_text("#side") + u.page.inner_text("#message"), "SYS-14 an empty question asks for one")
    for q in ["asdfghjkl", "x" * 2000, '<img src=x onerror="window.__pwned=1">', "<script>window.__pwned=1</script>",
              "what stock should I buy", "which bank is best", "find me a job near me", "🤑💸 money??", "simpler", "more detail"]:
        u.ask(q)
    replies = chat_replies(u)
    u.check(len(replies) >= 8, f"SYS-14 every question gets a reply ({len(replies)})")
    named = [n for n in NAMES if any(re.search(r"\b" + re.escape(n) + r"\b", r) for r in replies)]
    u.check(not named, f"SYS-14 no bank, stock or firm named in a reply {named}")
    u.check(not any(re.search(r"apply now|now hiring|\$\d+(\.\d\d)?\s*(/|an|per)\s*h(ou)?r", r, re.I) for r in replies),
            "SYS-14 no job listing in a reply")
    for _ in range(12):
        if not u.has("chat.next"):
            break
        u.press("chat.next")


def sys15(u):
    u.answer()
    u.deal()
    u.press("deck.keep")
    u.make_plan()
    u.page.locator("#path .item.step").first.locator("button[data-action='step.more']").click()
    u.after("open the first step's More")
    view = u.page.locator("#path button[data-action='source.open']:visible").first
    if view.count():
        view.click()
        u.after("View source")
        t = u.page.inner_text("#panels")
        u.check(u.screen() == "source", "SYS-15 View source opens the viewer")
        link = u.page.locator("#panels a[target='_blank']")
        u.check(link.count() >= 1 and (link.first.get_attribute("rel") or "").find("noopener") >= 0,
                "SYS-15 Open the original is a new-tab link with noopener")
        u.check(bool(re.search(r"https?://", t)), "SYS-15 the viewer shows the URL")
        u.check(u.page.locator("#mark").count() == 1, "SYS-15 a step's View source marks the line it cites")
    u.ask("what is an index fund")
    src = u.page.locator("#side button[data-action='source.open']:visible")
    if src.count():
        src.last.click()
        u.after("open the source from a chat reply")
        u.check(u.page.locator("#mark").count() == 1, "SYS-15 a viewer from the chat marks the quote")
    u.tab("sources")
    n = u.page.locator("#panels button[data-action='source.open']").count()
    for k in range(n):
        u.page.locator("#panels button[data-action='source.open']").nth(k).click()
        u.after(f"open source {k + 1} of {n}")
        u.tab("sources")


def sys16(u):
    for age, want in [("15", True), ("25", False)]:
        u.page.evaluate("() => localStorage.clear()")
        u.load(reload=True)
        u.answer(age=age, goals=("business",), picks=("business-buyers",))
        u.deal()
        u.swipe_all()
        u.make_plan()
        u.see_all()
        n = u.page.locator("#path .helper").count()
        u.check((n > 0) == want, f"SYS-16 age {age}: helper notes on the plan {n}")
        with u.page.expect_download() as d:
            u.press("plan.file")
        text = pathlib.Path(d.value.path()).read_text()
        has = "Under 18" in text or "parent or guardian" in text or "responsible adult" in text
        u.check(has == want, f"SYS-16 age {age}: helpers in the plan file {has}")


def sys17(u):
    u.answer()
    u.deal()
    u.press("deck.keep")
    u.press("deck.keep")
    u.make_plan()
    steps = u.page.locator("#path .item.step").count()
    u.press("plan.keep")
    u.load(reload=True)
    u.check(s("path.restored") in u.page.inner_text("#panels") or u.screen() == "path", "SYS-17 the kept plan comes back")
    u.tab("path")
    u.check(u.page.locator("#path .item.step").count() == steps, "SYS-17 with the same steps")
    u.page.locator("#path .item.step").first.locator("button[data-action='plan.done']").click()
    u.after("tick the first step done")
    u.load(reload=True)
    u.tab("path")
    tick = u.page.locator("#path .item.step").first.locator("button[data-action='plan.done']")
    u.check(tick.get_attribute("aria-pressed") == "true", "SYS-17 a step ticked after keeping stays ticked")
    u.press("plan.forget")
    u.load(reload=True)
    u.check(u.screen() == "intake" and not u.tab_enabled("path"), "SYS-17 after Forget a reload starts clean")


def sys18(p, engine, base):
    """Each broken save in a fresh context, seeded before the page loads."""
    steps = [st["id"] for st in PATHWAYS[0]["steps"]]
    saves = {
        "not json": "not json",
        "{}": "{}",
        "an unknown step": json.dumps({"version": 1, "steps": [steps[0], "no-such-step"], "sources": [], "topic": "", "done": []}),
        "200,000 characters": "x" * 200_000,
    }
    for name, text in saves.items():
        u = User(p, engine, base, "SYS-18", storage=text)
        u.check(u.screen() in {"intake", "path"}, f"SYS-18 a save holding {name} still starts")
        if name == "an unknown step" and u.tab_enabled("path"):
            u.tab("path")
            ids = [e for e in u.page.locator("#path .item.step").evaluate_all("es => es.map(e => e.id)")]
            u.check("no-such-step" not in ids, f"SYS-18 the unknown step is dropped {ids}")
        if u.screen() != "intake":
            u.tab("intake")
        u.answer()
        u.deal()
        u.check(u.screen() == "deck", f"SYS-18 with a save holding {name}, a new deal works")
        u.close()


def sys19(u):
    u.tick("goals", "job")
    for pk in ["job-resume", "job-find"]:
        u.tick("pref-job", pk)
    on = lambda pk: u.page.get_attribute(f"#option-pref-job-{pk}", "aria-pressed") == "true"
    u.check(on("job-find") and not on("job-resume"), "SYS-19 one pick per goal")
    u.tick("pref-job", "job-find")
    u.check(not on("job-find"), "SYS-19 pressing the pressed pick clears it")
    for g in INTAKE["prefs"]:
        if g["goal"] != "job":
            u.tick("goals", g["goal"])
        u.tick(f"pref-{g['goal']}", g["choices"][-1]["id"])
    u.check(on("job-gigs"), "SYS-19 a pick in every goal")
    u.tick("goals", "job")
    u.check(u.page.locator("#field-pref-job").count() == 0, "SYS-19 unticking a goal hides its question")
    u.tick("goals", "job")
    # Found: the pick comes back with its goal, as every other answer stays
    # while it's hidden; what's shown pressed is what counts (R4.25).
    u.check(on("job-gigs"), "SYS-19 ticking the goal again brings its pick back")
    u.tick("pref-job", "job-resume")
    u.fill("age", "16")
    u.fill("money", "500")
    u.fill("zip", "27601")
    u.tick("time_frame", "few")
    u.tick("experience", "new")
    u.deal()
    # Every goal has a pick, so in each deck the picked pathways come before
    # the rest (pathways::decks); the jobs deck holds the resume card.
    picks = {"job-resume"} | {g["choices"][-1]["id"] for g in INTAKE["prefs"] if g["goal"] != "job"}
    by_title = {p["title"]: p for p in PATHWAYS}
    decks = {}
    for _ in range(60):
        if u.has("deck.keep"):
            c = u.counter()
            decks.setdefault(c[2], []).append(u.card())
            u.press("deck.skip")
        elif u.has("deck.next"):
            u.press("deck.next")
        else:
            break
    resume = next(p["title"] for p in PATHWAYS if p["id"] == "job-resume")
    for k, cards in decks.items():
        flags = [bool(set(by_title[h].get("prefs", [])) & picks) for h in cards]
        u.check(flags == sorted(flags, reverse=True), f"SYS-19 deck {k}: picked cards first {list(zip(cards, flags))}")
    u.check(any(resume in cards for cards in decks.values()), "SYS-19 the resume card is dealt")
    # With only the resume pick, the jobs deck opens on it (PLANS.md).
    u.tab("intake")
    for g in INTAKE["prefs"]:
        if g["goal"] != "job":
            u.tick("goals", g["goal"])
    u.deal()
    firsts = []
    for _ in range(40):
        if u.has("deck.keep"):
            c = u.counter()
            if c[0] == 1:
                firsts.append(u.card())
            u.press("deck.skip")
        elif u.has("deck.next"):
            u.press("deck.next")
        else:
            break
    u.check(resume in firsts, f"SYS-19 with the resume pick alone, a deck opens on it {firsts}")


def sys20(u):
    for screen in ["sources", "about", "criteria", "intake"]:
        u.tab(screen)
        u.check(u.screen() == screen, f"SYS-20 the {screen} tab opens before answering")
    for screen in ["deck", "path"]:
        u.check(not u.tab_enabled(screen), f"SYS-20 {screen} is greyed out")
        u.tab(screen)
        u.check(u.screen() == "intake", f"SYS-20 the greyed-out {screen} tab does nothing")


def small_targets(u):
    return u.page.evaluate(
        """(px) => [...document.querySelectorAll('#panels button, #nav button, #panels input')]
          .filter(e => e.offsetParent !== null)
          .map(e => [e.textContent.trim() || e.id, e.getBoundingClientRect()])
          .filter(([, r]) => r.height < px)
          .map(([n, r]) => n + ' ' + r.width.toFixed() + 'x' + r.height.toFixed())""",
        LOOK["touch_px"],
    )


def broken_labels(u):
    """Visible buttons and headings that take more lines than they have words."""
    return u.page.evaluate(
        """() => [...document.querySelectorAll('#panels button, #panels .item-heading, #panels h2')].filter(b => b.offsetParent).map(b => {
             const text = b.textContent.trim();
             if (!text) return null;
             const r = document.createRange();
             r.selectNodeContents(b);
             const tops = new Set([...r.getClientRects()].filter(x => x.width > 0).map(x => Math.round(x.top)));
             return tops.size > text.split(/\\s+/).length + (b.querySelector('svg') ? 1 : 0) ? text + ' ' + tops.size + ' lines' : null;
           }).filter(Boolean)"""
    )


def sys21(u):
    u.answer()
    broken = broken_labels(u)
    u.check(not broken, f"SYS-21 on Your answers no label breaks inside a word {broken[:4]}")
    u.deal()
    zoomed = u.page.evaluate("() => document.documentElement.style.fontSize") == "200%"
    # Both read in one instant: the deck scrolls into place for its first 160 ms or so, and
    # two separate reads could catch the buttons at different points of that move (R4.32).
    k, sk = u.page.evaluate("""() => ['keep', 'skip'].map(a => {
        const b = document.querySelector(`button[data-action='deck.${a}']`);
        if (!b) return null;
        const r = b.getBoundingClientRect();
        return {x: r.x, y: r.y, width: r.width, height: r.height};
    })""")
    if not zoomed:
        u.check(k and sk and abs(k["y"] - sk["y"]) < k["height"] / 2 and k["x"] > sk["x"],
                f"SYS-21 at normal text Skip and Keep sit side by side, Keep on the right {k} {sk}")
    # P32: the card's words show. Once the arrival clip is gone, each step's
    # headline on the card, scrolled to the middle of the screen, is the
    # element there, not the pinned Skip and Keep bar or the clip.
    u.page.wait_for_function("() => { const c = document.getElementById('clip'); return !c || c.hidden; }", timeout=15000)
    hidden = u.page.evaluate("""() => [...document.querySelectorAll('#card .item-heading')].map(h => {
        h.scrollIntoView({block: 'center'});
        // the middle of its first line: between two lines is its parent
        const r = h.getClientRects()[0];
        const at = document.elementFromPoint(r.left + Math.min(r.width / 2, 20), r.top + r.height / 2);
        return h.contains(at) ? null : h.textContent.trim() + ' under ' + (at ? (at.className || at.tagName) : 'nothing');
    }).filter(Boolean)""")
    u.check(not hidden, f"SYS-21 every headline on the card shows, none under a bar {hidden[:3]}")
    if zoomed:
        nav = u.page.evaluate("""() => { const n = document.querySelector('nav'); const m = getComputedStyle(n);
            return [n.scrollWidth > n.clientWidth, (m.maskImage || m.webkitMaskImage || 'none') !== 'none']; }""")
        u.check(nav[0] and nav[1], f"SYS-21 the tab row runs past the screen and fades at its edge {nav}")
    for action in ["deck.keep", "deck.skip"]:
        box = u.page.locator(f"button[data-action='{action}']").bounding_box()
        vw = u.page.evaluate("() => window.innerWidth")
        u.check(box and box["x"] >= 0 and box["x"] + box["width"] <= vw + 1, f"SYS-21 {action} fits across the screen {box}")
    small = small_targets(u)
    u.check(not small, f"SYS-21 every target at least {LOOK['touch_px']}px tall {small[:4]}")
    broken = broken_labels(u)
    u.check(not broken, f"SYS-21 no button label breaks inside a word {broken[:4]}")
    u.swipe_all()
    u.make_plan()
    small = small_targets(u)
    u.check(not small, f"SYS-21 every plan target at least {LOOK['touch_px']}px tall {small[:4]}")
    broken = broken_labels(u)
    u.check(not broken, f"SYS-21 on the plan no label breaks inside a word {broken[:4]}")


def sys22(u):
    sys01(u)
    u.answer()
    u.deal()
    u.swipe_all()
    u.make_plan()
    u.page.wait_for_timeout(600)
    covered = u.page.evaluate("() => { const c = document.getElementById('clip'); return c && !c.hidden && getComputedStyle(c).pointerEvents !== 'none'; }")
    u.check(not covered, "SYS-22 no clip takes the taps")


def sys23(u):
    u.answer(money="437.19")
    u.deal()
    u.press("deck.keep")
    u.press("deck.keep")
    u.make_plan()
    u.press("plan.print")
    fulls = u.page.locator("#path .item.step .more-text").all_inner_texts()
    printed = u.page.evaluate("() => window.__printed || 0")
    closed = u.page.locator("#path .item.step:not(:has(.more-text))").count()
    u.check(printed == 1, "SYS-23 Print opens the print dialog once")
    u.check(closed == 0, f"SYS-23 every step is open to print ({closed} closed)")
    with u.page.expect_download() as d:
        u.press("plan.file")
    text = pathlib.Path(d.value.path()).read_text()
    missing = [f[:40] for f in fulls if f not in text]
    u.check(fulls and not missing, f"SYS-23 the file holds every step's full text {missing[:3]}")
    u.check(s("path.file_foot") in text, "SYS-23 the file says any investment can lose value")
    u.check("27601" not in text and "437" not in text, "SYS-23 no ZIP or money in the file")


MONKEY_TEXT = ["16", "500", "27601", "0", "-1", "abc", "😀😀😀", "x" * 5000, "<b>hi</b>", '<img src=x onerror="window.__pwned=1">',
               "1,000.00", "99999999999999", "27601-1234", "   ", "'; DROP TABLE x; --", "‮evil", "１２３", "%s%s%n"]
MONKEY_KEYS = ["ArrowLeft", "ArrowRight", "Enter", "Tab", "Escape", " ", "Backspace"]


def monkey(u, seed):
    rng = random.Random(seed)
    u.plan = f"SYS-24 seed {seed}"
    for step in range(STEPS):
        roll = rng.random()
        try:
            if roll < 0.62:
                buttons = u.page.locator("#panels button:visible:enabled, #nav button:visible:enabled, #side button:visible:enabled")
                n = buttons.count()
                if n:
                    k = rng.randrange(n)
                    b = buttons.nth(k)
                    label = (b.inner_text() or b.get_attribute("aria-label") or "?").strip()[:24]
                    action = b.get_attribute("data-action") or ""
                    if action == "plan.file":
                        with u.page.expect_download():
                            b.click()
                    else:
                        b.click()
                    u.after(f"#{step} press {label!r} ({action})")
            elif roll < 0.82:
                boxes = u.page.locator("#panels input:visible, #panels textarea:visible, #side input:visible")
                n = boxes.count()
                if n:
                    box = boxes.nth(rng.randrange(n))
                    text = rng.choice(MONKEY_TEXT)
                    box.fill(text)
                    if rng.random() < 0.5:
                        box.press("Enter")
                    u.after(f"#{step} type {text[:16]!r} in {box.get_attribute('id')}")
            elif roll < 0.95:
                k = rng.choice(MONKEY_KEYS)
                u.page.keyboard.press(k)
                u.page.wait_for_timeout(400 if k == "Backspace" else 0)
                if not u.page.url.startswith(u.base):
                    # WebKit's Backspace goes back a page, as a browser may;
                    # that's the user leaving, not the app failing (R4.25).
                    u.check(True, f"SYS-24 #{step} {k!r} left the page; it reopens clean")
                    u.load()
                    continue
                u.after(f"#{step} key {k!r}")
            elif roll < 0.98 and u.page.locator("#card").count():
                u.swipe(rng.choice([-220, -40, 40, 220]))
            else:
                u.load(reload=True)
        except Exception as e:  # a control vanished between finding and pressing it
            msg = str(e).split("\n")[0]
            if "Timeout" in msg:
                u.check(False, f"SYS-24 #{step} a control on screen couldn't be pressed: {msg[:120]}")
            u.after(f"#{step} (skipped: {msg[:60]})")
    u.check(True, f"SYS-24 seed {seed}: {STEPS} random actions, checked after each")


def sys25(u):
    """The one who leaves halfway: reloads, then goes back, with answers typed."""
    guarded = "() => typeof window.onbeforeunload === 'function'"
    u.check(not u.page.evaluate(guarded), "SYS-25 a fresh page lets you leave")
    u.fill("age", "16")
    u.check(u.page.evaluate(guarded), "SYS-25 one typed answer and leaving asks first")
    if u.engine == "chromium":
        u.load(reload=True)
        u.check(u.asked == 1, f"SYS-25 the reload asked first ({u.asked})")
    u.answer()
    u.deal()
    u.press("deck.keep")
    u.make_plan()
    u.check(u.page.evaluate(guarded), "SYS-25 with a plan, leaving asks first")
    u.press("plan.start_over")
    u.check(not u.page.evaluate(guarded), "SYS-25 after Start over, nothing to lose, so no asking")



def sys26(u):
    u.answer()
    u.deal()
    u.press("deck.keep")
    u.make_plan()
    before = u.page.inner_text("#path")
    u.ask("what is an index fund")
    u.check(u.page.inner_text("#path") == before, "SYS-26 a question leaves the plan as it was")
    add = u.page.locator("#side button[data-action='chat.add']:visible")
    u.check(add.count() == 1, f"SYS-26 the answer offers Add this to my plan ({add.count()})")
    if add.count():
        add.last.click()
        u.after("Add this to my plan")
        u.check("Index funds" in u.page.inner_text("#path"), "SYS-26 after the button the plan starts with Index funds")
        sheet = u.page.locator("#sheet-toggle")
        if sheet.count() and sheet.is_visible():
            u.check(u.page.get_attribute("#side", "data-open") == "false", "SYS-26 on a phone the sheet puts itself away")

PLANS = {
    "SYS-01": sys01, "SYS-02": sys02, "SYS-03": sys03, "SYS-04": sys04, "SYS-05": sys05, "SYS-06": sys06,
    "SYS-07": sys07, "SYS-08": sys08, "SYS-09": sys09, "SYS-10": sys10, "SYS-11": sys11, "SYS-12": sys12,
    "SYS-13": sys13, "SYS-14": sys14, "SYS-15": sys15, "SYS-16": sys16, "SYS-17": sys17, "SYS-18": None,
    "SYS-19": sys19, "SYS-20": sys20, "SYS-21": sys21, "SYS-22": sys22, "SYS-23": sys23, "SYS-24": None, "SYS-25": sys25,
    "SYS-26": sys26,
}
OPTIONS = {"SYS-21": [dict(width=320), dict(width=390, zoom=200)], "SYS-22": [dict(dark=True, reduced=True)]}


def main():
    only = [a for a in sys.argv[1:] if a.startswith("SYS-")]
    plans = [k for k in PLANS if not only or k in only]
    origin = os.environ.get("BUILDER_ORIGIN", "").rstrip("/")
    server = None
    if not origin:
        if not (DIST / "index.html").exists():
            sys.exit("dist/ is missing: run scripts/build.sh first")
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=str(DIST)))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        origin = "http://%s:%d" % server.server_address[:2]
    with sync_playwright() as p:
        for engine in ENGINES:
            print(f"\n[{engine}]")
            for plan in plans:
                before = len(RESULTS)
                try:
                    if plan == "SYS-18":
                        sys18(p, engine, origin)
                    elif plan == "SYS-24":
                        for seed in SEEDS:
                            u = User(p, engine, origin, plan)
                            monkey(u, seed)
                            u.close()
                    else:
                        for opts in OPTIONS.get(plan, [{}]):
                            u = User(p, engine, origin, plan, **opts)
                            PLANS[plan](u)
                            u.close()
                except Exception as e:
                    RESULTS.append((plan, engine, False, f"{plan} stopped: {str(e).splitlines()[0][:200]}"))
                mine = RESULTS[before:]
                bad = [r for r in mine if not r[2]]
                print(f"  {'FAIL' if bad else 'pass'} {plan}: {len(mine) - len(bad)} of {len(mine)} checks")
                for r in bad[:6]:
                    print("      - " + r[3])
                if len(bad) > 6:
                    print(f"      ... and {len(bad) - 6} more")
    if server:
        server.shutdown()
    bad = [r for r in RESULTS if not r[2]]
    print(f"\nSYSTEM TESTS: {len(RESULTS) - len(bad)} of {len(RESULTS)} checks passed in {', '.join(ENGINES)}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
