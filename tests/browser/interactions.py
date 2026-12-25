"""Goal Pathways in a real browser, run by check.py in every engine.

check.py has already loaded the page, waited for ready, and let it idle.
Expected values are worked out by hand from the data files and the brief
(C4), never copied from the tool's own output:

- The mockups' user (16, $500, 27601, investing and a job, one to five years,
  new) is dealt the investing deck first; its first card is inv-learn,
  "Get to know investing", and its second is inv-start, "Open an account
  and start small" (data/pathways.json; worked in crates/core/tests/app.rs).
- A swipe, a button and an arrow key each move to that second card.
- After ready, the page makes no request at all (the privacy kit), and the
  only thing left in storage is the saves kit's one key, holding ids.
- The mobile kit (P13, GP-Q16 A): in webkit-iphone and webkit-ipad the card
  is swiped by a finger (a PointerEvent with pointerType "touch"), menus are
  tapped, and every target is at least data/look.json's touch_px. On a phone
  (narrower than 900 CSS pixels) the side chat is a closed sheet that leaves
  Keep and Skip uncovered until its button opens it.
"""

import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
STRINGS = json.loads((ROOT / "data" / "strings.json").read_text())
LOOK = json.loads((ROOT / "data" / "look.json").read_text())
PATHWAYS = json.loads((ROOT / "data" / "pathways.json").read_text())["pathways"]
INTAKE = json.loads((ROOT / "data" / "intake.json").read_text())
FIRST = "Get to know investing"
SECOND = "Your first investing account"


def answer(page):
    page.fill("#input-age", "16")
    page.fill("#input-money", "500")
    page.fill("#input-zip", "27601")
    page.click("#option-goals-investing")
    page.click("#option-goals-job")
    page.click("#option-time_frame-few")
    page.click("#option-experience-new")
    page.click("button[data-action='intake.done']")
    page.wait_for_selector("body[data-screen='deck']")


def touch_swipe(page, dx, finish="pointerup"):
    """A finger on the card, moved dx CSS pixels, then lifted or cancelled."""
    page.evaluate(
        """([dx, finish]) => {
          const card = document.getElementById('card');
          const r = card.getBoundingClientRect();
          const x = r.left + r.width / 2, y = r.top + r.height / 2;
          const at = (type, px) => card.dispatchEvent(new PointerEvent(type, {
            pointerId: 7, pointerType: 'touch', isPrimary: true, bubbles: true,
            clientX: px, clientY: y }));
          at('pointerdown', x);
          at('pointermove', x + dx / 3);
          at('pointermove', x + dx);
          at(finish, x + dx);
        }""",
        [dx, finish],
    )


def open_chat(page):
    """On a phone the side chat is a sheet: open it, as a reader would."""
    if page.is_visible("#sheet-toggle") and page.get_attribute("#side", "data-open") == "false":
        page.tap("#sheet-toggle")


def small_targets(page):
    """Visible buttons, links drawn as buttons and inputs under touch_px."""
    return page.evaluate(
        """(px) => [...document.querySelectorAll('button, a.button, input')]
          .filter(e => e.offsetParent !== null)
          .map(e => [e.textContent.trim() || e.id, e.getBoundingClientRect()])
          .filter(([, r]) => r.height < px || r.width < px)
          .map(([name, r]) => name + ' ' + r.width.toFixed() + 'x' + r.height.toFixed())""",
        LOOK["touch_px"],
    )


def card_heading(page):
    return page.inner_text("#card h2")


def watch_flings(page):
    """Note each card that flies off (T56) as its copy is added to the page."""
    page.evaluate("""() => { window.__flings = []; new MutationObserver((ms) => ms.forEach((m) =>
        m.addedNodes.forEach((n) => { if (n.classList && n.classList.contains('fling')) window.__flings.push(n.style.transform); })))
        .observe(document.body, { childList: true }); }""")


def fling_want(page, keep):
    """What look.json's fling says a kept or skipped card does, worked out here."""
    if page.evaluate("() => matchMedia('(prefers-reduced-motion: reduce)').matches"):
        return []
    way = "" if keep else "-"
    return [f"translateX({way}{LOOK['fling']['x']}vw) rotate({way}{LOOK['fling']['deg']}deg)"]


def fresh(page):
    page.evaluate("() => localStorage.clear()")
    page.reload()
    page.wait_for_selector("body[data-ready='true']", state="attached")


def run(page, check, engine):
    # Leaving with answers asks first (R4.27); a reader who reloads says yes.
    page.on("dialog", lambda d: d.accept())
    requests = []
    # A blob: URL is a clip the page already holds in memory (fetched at
    # start-up, R3.16): reading it sends nothing over the network, as
    # check.py's same_origin already counts it. Every other request counts.
    page.on("request", lambda r: None if r.url.startswith("blob:") else requests.append(r.url))

    check(page.inner_text("#title") == STRINGS["app.title"], "the title from data/strings.json is drawn")
    check(page.get_attribute("body", "data-screen") == "intake", "the intake screen is shown first")
    # Six questions, then the optional questions under their heading (P44).
    check(page.locator(".field").count() == 6 + 1 + len(INTAKE["more"]), "six questions are asked, then the optional ones")
    # The look (P46): a bar counting the questions answered, and an icon
    # beside each of the six.
    check(page.locator("#progress .bar-fill").count() == 1
          and STRINGS["intake.progress"].replace("{answered}", "0").replace("{count}", "6") in page.inner_text("#progress"),
          "a bar counts the questions answered")
    check(page.locator(".field.asked .q-icon svg").count() == len(INTAKE["icons"]), "each question has its icon")
    # Astra's signpost (T55) shows beside the questions, from the copy the page
    # fetched at start-up, and says nothing to a screen reader (alt="").
    sign = page.locator("#intake img.art.top")
    check(sign.count() == 1 and sign.evaluate(
        "i => i.complete && i.naturalWidth > 0 && i.alt === '' && i.src.startsWith('blob:')"),
        "the signpost picture shows, loaded at start-up, with no words")
    # A press keeps the page where it was (R4.86): with the optional
    # questions scrolled into view, picking one leaves the page there. WebKit
    # doesn't focus a tapped button, and the page used to jump to the top.
    more_tile = page.locator("[id^=option-more-interests]").first
    more_tile.scroll_into_view_if_needed()
    before = page.evaluate("() => scrollY")
    more_tile.click()
    page.wait_for_timeout(300)
    check(before > 0 and page.evaluate("() => scrollY") == before, f"a press keeps the page where it was {before}")
    more_tile.click()

    # Typing keeps the caret: the form is drawn again on every keystroke.
    page.click("#input-age")
    page.keyboard.type("16")
    check(page.input_value("#input-age") == "16", "typing two digits in a row keeps both")

    page.fill("#input-age", "")
    page.click("button[data-action='intake.done']")
    check(page.get_by_text(STRINGS["intake.age.missing"]).count() == 1, "a missing age says what to type")
    answer(page)
    check(card_heading(page) == FIRST, f"the first card is {FIRST!r}")
    check("27601" not in page.inner_text("body"), "the zip code is not shown once it gave a state")

    # Three ways to keep the first card, each from the same start.
    page.keyboard.press("ArrowRight")
    by_key = card_heading(page)
    check(not requests, f"no request while answering and swiping {requests}")
    check(by_key == SECOND, f"the right arrow keeps the card and shows {SECOND!r} (got {by_key!r})")

    fresh(page)
    answer(page)
    watch_flings(page)
    page.click("button[data-action='deck.keep']")
    check(card_heading(page) == SECOND, "the Keep button does the same as the arrow")
    # T56: the kept card flies off to the right; no clip pops up over the deck.
    flings = page.evaluate("() => window.__flings")
    check(flings == fling_want(page, True), f"a kept card flies off to the right {flings}")
    check(page.locator("#clip:not([hidden])").count() == 0, "no clip pops up over the deck after Keep")
    page.wait_for_timeout(LOOK["fling"]["ms"] + 200)
    check(page.locator(".fling").count() == 0, "the card that flew off is gone from the page")
    page.evaluate("() => { window.__flings = []; }")
    page.click("button[data-action='deck.skip']")
    flings = page.evaluate("() => window.__flings")
    check(flings == fling_want(page, False), f"a skipped card flies off to the left {flings}")

    fresh(page)
    answer(page)
    box = page.locator("#card").bounding_box()
    # The middle of the part of the card on screen, where a finger would go:
    # with a deck's cover the card is taller than a phone's screen, and its
    # own middle can be above the top edge (R4.95).
    top = max(box["y"], 0)
    bottom = min(box["y"] + box["height"], page.viewport_size["height"])
    y = (top + bottom) / 2
    x = box["x"] + box["width"] / 2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 60, y, steps=4)
    page.mouse.move(x + 200, y, steps=4)
    page.mouse.up()
    check(card_heading(page) == SECOND, "a swipe right does the same as the button")

    page.keyboard.press("ArrowLeft")
    check(card_heading(page) != SECOND, "the left arrow skips the card")

    # The mobile kit's checks, in every engine; the finger and the sheet only
    # where the engine is a touch device or a phone's width.
    touch = engine.endswith(("-iphone", "-ipad"))
    fresh(page)
    answer(page)
    check(page.evaluate("() => getComputedStyle(document.documentElement).touchAction") == "manipulation",
          "the page has touch-action: manipulation (no double-tap zoom)")
    check(page.evaluate("() => getComputedStyle(document.getElementById('card')).touchAction") == "pan-y",
          "the card has touch-action: pan-y (a sideways drag is the swipe)")
    small = small_targets(page)
    check(not small, f"every target on the deck is at least {LOOK['touch_px']} CSS pixels {small}")
    check(page.evaluate("() => document.documentElement.scrollWidth <= innerWidth"),
          "the deck fits the screen's width")
    phone = page.evaluate("() => innerWidth < 900")
    if phone:
        check(page.get_attribute("#side", "data-open") == "false" and not page.is_visible("#ask"),
              "on a phone the side chat starts as a closed sheet")
        # A card taller than the screen pins its buttons (Skip, Keep and,
        # under them, Done swiping) to the foot of the screen, where the
        # sheet's bar is. The check stretches the card past the screen and
        # looks at every button, not only Keep (R4.15).
        covered = page.evaluate(
            """() => { const card = document.getElementById('card');
                       card.style.minHeight = (innerHeight * 2) + 'px';
                       scrollTo(0, card.getBoundingClientRect().top + scrollY);
                       const bar = document.getElementById('side').getBoundingClientRect();
                       const hidden = [...card.querySelectorAll('.actions button')].filter(b => {
                         const r = b.getBoundingClientRect();
                         const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
                         return r.bottom > bar.top || !(hit && b.contains(hit)); }).map(b => b.dataset.action);
                       card.style.minHeight = '';
                       scrollTo(0, 0);
                       return hidden; }""")
        check(not covered, f"the closed sheet leaves Keep and the card's other buttons uncovered {covered}")
        page.tap("#sheet-toggle")
        check(page.is_visible("#ask") and page.evaluate("() => document.activeElement.id") == "ask",
              "the sheet's button opens the chat with the cursor in the box")
        page.tap("#sheet-toggle")
        check(page.get_attribute("#side", "data-open") == "false", "the sheet's button closes it again")
    else:
        check(not page.is_visible("#sheet-toggle") and page.is_visible("#ask"),
              "on a wide screen the side chat sits beside the deck, with no sheet button")

    touch_swipe(page, 200, "pointercancel")
    check(card_heading(page) == FIRST, "a cancelled finger puts the card back and keeps nothing")
    if touch:
        touch_swipe(page, 200)
        check(card_heading(page) == SECOND, "a finger swiped right keeps the card")
        fresh(page)
        answer(page)
        page.tap("button[data-action='deck.keep']")
        check(card_heading(page) == SECOND, "tapping Keep does the same as the finger")
    # Back to where the swipes above left it: the first card kept, the
    # second skipped, so the path below has the explainer steps.
    fresh(page)
    answer(page)
    page.click("button[data-action='deck.keep']")
    page.keyboard.press("ArrowLeft")

    # Done swiping asks first (P16, GP-Q32 A); Keep swiping goes back to the
    # same card, and the arrow keys do nothing while the question shows.
    third = card_heading(page)
    page.click("button[data-action='deck.done']")
    check(page.get_by_text(STRINGS["deck.confirm"], exact=True).count() == 1
          and page.locator("button[data-action='plan.make']").count() == 1,
          "Done swiping asks first, with Make my plan")
    page.keyboard.press("ArrowRight")
    check(page.locator("button[data-action='plan.make']").count() == 1, "the arrow keys wait while the question shows")
    page.click("button[data-action='deck.back']")
    check(card_heading(page) == third, "Keep swiping goes back to the same card")

    # The side chat quotes a passage and rebuilds the path around its topic.
    open_chat(page)
    page.fill("#ask", "help walk me through this pathway but build it around investing and explaining how to invest")
    page.keyboard.press("Enter")
    quote = page.locator("#chat blockquote").first.inner_text()
    sources = json.loads((ROOT / "data" / "sources.json").read_text())["texts"]
    check(any(quote in t for t in sources.values()), "the chat's quote is in a saved source, word for word")
    if phone:
        # P31: on a phone the newest reply starts below the sticky Close bar,
        # not under it.
        page.wait_for_timeout(900)
        gap = page.evaluate("""() => document.getElementById('chat-last').getBoundingClientRect().top
            - document.getElementById('sheet-toggle').getBoundingClientRect().bottom""")
        check(gap >= 0, f"the newest reply starts below the Close bar ({gap:.0f} px)")

    page.click("nav button >> nth=2")
    page.wait_for_selector("body[data-screen='path']")
    check(page.locator("#path .item.step").count() > 0, "your path lists steps")
    # One step at a time (P40, GP-Q52 A): the plan opens on one step; Next,
    # Back and "Done, next step" are buttons and keys, and the chart keeps up.
    def step_line():
        return [t for t in page.locator("#path p.line").all_inner_texts() if t.startswith("Step ")][:1]
    first_line = step_line()
    total = first_line[0].split(" of ")[1] if first_line else "?"
    check(page.locator("#path .item.step").count() == 1 and first_line == [f"Step 1 of {total}"]
          and page.locator("#step-nav button").count() == 3,
          "the plan opens on one step, with Back, Done and Next")
    page.click("#step-nav button[data-action='plan.next']")
    check(step_line() == [f"Step 2 of {total}"], "Next shows the next step")
    page.keyboard.press("ArrowLeft")
    check(step_line() == [f"Step 1 of {total}"], "the left arrow goes back, like Back")
    bar_before = page.locator("#chart .bar-text").first.inner_text()
    page.keyboard.press("d")
    check(step_line() == [f"Step 2 of {total}"] and page.locator("#chart .bar-text").first.inner_text() != bar_before,
          "D marks the step done and moves on, and the chart keeps up")
    page.click("#step-nav button[data-action='plan.back']")
    check(page.locator("#step-now button[data-action='plan.done']").get_attribute("aria-pressed") == "true",
          "the step just done shows its tick")
    page.click("#step-now button[data-action='plan.done']")  # untick it, so the list's checks start clean
    page.click("button[data-action='plan.all']")
    check(page.locator("#path .item.step").count() > 1, "See all steps shows the whole plan")
    # T55: Start here's picture shows; a step with a diagram opens it under
    # its full text, every panel loaded and captioned from data/pictures.json.
    check(page.locator("#when-first img.art").evaluate("i => i.complete && i.naturalWidth > 0"),
          "Start here shows its picture")
    # P45 (T50): the plan's heading and each step's headline are bold.
    weights = page.evaluate("""() => ['#path h2', '#path .item.step .item-heading']
        .map(q => Number(getComputedStyle(document.querySelector(q)).fontWeight))""")
    check(all(w >= 700 for w in weights), f"the plan's headings are bold {weights}")
    check(page.get_by_text(STRINGS["path.lose"]).count() >= 1, "the path says any investment can lose value")
    # A step shows its picture, headline and line; More opens the full text
    # (P18, GP-Q33 A), and Done is a round tick that says whether it's pressed.
    # Start here opens with its full text and says what it holds (T28); a
    # step under a later group shows its picture and short words until More.
    first = page.locator("#path .item.step").first
    check(first.locator(".more-text").count() == 1, "a step under Start here opens with its full text")
    check(page.locator("#when-first .item-text").count() == 1, "Start here says how many steps and from where")
    later = page.locator("#path .item.group:not(#when-first) ~ .item.step").first
    check(later.locator(".pic svg").count() == 1 and later.locator(".more-text").count() == 0,
          "a closed step shows its picture and short words, not the full text")
    later.locator("button[data-action='step.more']").click()
    check(later.locator(".more-text").count() == 1 and later.locator("button[data-action='source.open']").count() == 1,
          "More opens the step's full text and its source")
    # P29: the full text is the app's words, so it sits above the source it
    # rests on, with no shaded box that reads as a quotation from it.
    order = later.evaluate("""el => { const m = el.querySelector('.more-text'), c = el.querySelector('.cite');
        return !!(m && c && (m.compareDocumentPosition(c) & Node.DOCUMENT_POSITION_FOLLOWING)); }""")
    shade = later.locator(".more-text").evaluate("el => getComputedStyle(el).backgroundColor")
    check(order and shade in ("rgba(0, 0, 0, 0)", "transparent"),
          "a step's full text comes before its source, not shaded like a quote")
    # The plan at a glance (T29): a bar for each group, its width from the core.
    bars = page.locator("#chart .bar-row")
    check(bars.count() == page.locator("#path .item.group").count(), "the chart has a bar for each group")
    # Each bar's share of its track is its group's steps over the longest
    # group's, counted here from the steps drawn (rounded to whole percent).
    shares = page.evaluate("""() => [...document.querySelectorAll('#chart .bar')].map(b =>
        b.getBoundingClientRect().width / b.parentElement.getBoundingClientRect().width)""")
    counts = page.evaluate("""() => [...document.querySelectorAll('#path .item.group')].map(g => {
        let n = 0, e = g.nextElementSibling;
        while (e && !e.classList.contains('group')) { if (e.classList.contains('step')) n++; e = e.nextElementSibling; }
        return n; })""")
    want = [round(n * 100 / max(counts)) / 100 for n in counts] if counts else []
    check(len(shares) == len(want) and all(abs(s - w) < 0.03 or (w < 0.1 and s < 0.15) for s, w in zip(shares, want)),
          f"each bar's length is its group's share of the steps {shares} {want}")
    step = first
    step.locator("button[data-action='plan.done']").click()
    check(step.locator("button[data-action='plan.done']").get_attribute("aria-pressed") == "true",
          "the round tick says the step is done")
    step.locator("button[data-action='plan.done']").click()
    check(not small_targets(page), f"every target on the plan is at least {LOOK['touch_px']} CSS pixels {small_targets(page)}")
    # Asking the chat for more detail opens every step; simpler closes them.
    open_chat(page)
    page.fill("#ask", STRINGS["chat.more_asks"][0])
    page.keyboard.press("Enter")
    steps = page.locator("#path .item.step").count()
    check(page.locator("#path .item.step .more-text").count() == steps, "asking for more detail opens every step")
    if phone:
        page.tap("#sheet-toggle")
    # An explainer's clip waits beside its step until pressed, then plays.
    fig = page.locator("#path figure.clip.inline").first
    idle = fig.locator("video").evaluate("v => v.paused && !v.getAttribute('src')")
    check(idle, "an explainer clip waits until it is pressed")
    fig.click()
    check(fig.locator("video").evaluate("v => !!v.getAttribute('src')"), "pressing an explainer plays it")
    open_chat(page)
    page.fill("#ask", STRINGS["chat.simpler_asks"][0])
    page.keyboard.press("Enter")
    check(page.locator("#path .item.step .more-text").count() == 0, "asking for it simpler closes every step")
    if phone:
        page.tap("#sheet-toggle")

    # Keep in this browser: one key, ids only.
    page.click("button[data-action='plan.keep']")
    stored = page.evaluate("() => Object.keys(localStorage)")
    check(len(stored) == 1 and stored[0].startswith("save:"), f"only the saves key is stored {stored}")
    text = page.evaluate("(k) => localStorage.getItem(k)", stored[0])
    check("27601" not in text and "500" not in text, "the save holds no zip code or money")
    requests.clear()
    page.reload()
    page.wait_for_selector("body[data-ready='true']", state="attached")
    check(page.get_attribute("body", "data-screen") == "path", "a kept path comes back on reload")
    # Every clip in the page's scheme loads before ready, whoever is looking,
    # so the clips fetched say nothing about the answers (R3.16).
    clips = json.loads((ROOT / "data" / "clips.json").read_text())["clips"]
    every = {f for c in clips for f in (c["file"], c["still"]) if f}
    # Paths relative to the page, so a site under a folder (GitHub Pages'
    # /goal-pathways/) compares the same as one at the root.
    here = page.url.split("index.html")[0]
    fetched = {u.split("?")[0][len(here):] for u in requests if "/media/" in u and u.startswith(here)}
    check(fetched == every, f"every clip loads at start, the same for anyone ({len(fetched)} of {len(every)} files)")
    # Astra's pictures too (T55): every one at start, so none says which card
    # or step is on screen.
    pics = json.loads((ROOT / "data" / "pictures.json").read_text())
    every = {p["file"] for p in pics["pictures"]} | {f["file"] for g in pics["diagrams"] for f in g["panels"]}
    fetched = {u.split("?")[0][len(here):] for u in requests if "/art/" in u and u.startswith(here)}
    check(fetched == every, f"every picture loads at start, the same for anyone ({len(fetched)} of {len(every)} files)")
    requests.clear()
    page.click("button[data-action='plan.forget']")
    check(page.evaluate("() => Object.keys(localStorage).length") == 0, "Forget leaves nothing stored")

    # The source viewer highlights the quoted passage; the original opens
    # only on a tap, with no referrer.
    page.click("nav button >> nth=3")
    page.wait_for_selector("body[data-screen='sources']")
    page.locator("#panels button[data-action='source.open']").first.click()
    page.wait_for_selector("#viewer")
    link = page.locator("#viewer a.button")
    check(link.get_attribute("rel") == "noopener noreferrer", "the original's link sends no referrer")

    # The privacy kit: after ready, no request at all, same origin included.
    check(not requests, f"no request after ready, between reloads {requests}")

    # The mobile kit's manifest: linked from the page, written from data, and
    # every icon it names loads from this origin as a PNG. Fetched through
    # Playwright's request API, which is not the page and so not a request
    # the privacy check above counts.
    base = page.url.split("/index.html")[0]
    found = page.request.get(base + "/" + page.get_attribute("link[rel=manifest]", "href"))
    man = found.json() if found.ok else {}
    check(man.get("name") == STRINGS["app.title"] and man.get("display") == "standalone",
          "the manifest loads, named from data/strings.json")
    icons = man.get("icons", [])
    bad = [i["src"] for i in icons
           if page.request.get(base + "/" + i["src"]).headers.get("content-type") != "image/png"]
    check(icons and not bad, f"every icon the manifest names loads as a PNG {bad}")
    touch_icon = page.get_attribute("link[rel=apple-touch-icon]", "href")
    check(page.request.get(base + "/" + touch_icon).ok, "the home-screen icon iOS uses loads")

    # P47 (T52): marking the last step done throws the confetti once and
    # asks "Still need help?"; Yes deals a deck of pathways not kept yet.
    fresh(page)
    answer(page)
    page.click("button[data-action='deck.keep']")
    page.click("button[data-action='deck.done']")
    page.click("button[data-action='plan.make']")
    page.wait_for_selector("body[data-screen='path']")
    total = int(step_line()[0].split(" of ")[1])
    for _ in range(total):
        page.keyboard.press("d")
    check(page.locator("#finish").is_visible() and page.locator("#confetti i").count() == len(LOOK["confetti"]),
          "the last step done throws the confetti and asks if you still need help")
    page.click("#finish button[data-action='plan.again']")
    check(page.get_attribute("body", "data-screen") == "deck" and page.get_by_text(STRINGS["deck.again"]).count() == 1
          and page.locator("#confetti i").count() == 0,
          "Yes deals a deck of the pathways not kept yet, and the confetti is gone")

    # T55: a step's diagram opens with its More, every panel loaded and
    # captioned from data/pictures.json. A scholarship plan, every card kept,
    # holds the 529 step.
    fresh(page)
    page.fill("#input-age", "16")
    page.fill("#input-money", "500")
    page.fill("#input-zip", "27601")
    page.click("#option-goals-scholarship")
    page.click("#option-time_frame-few")
    page.click("#option-experience-new")
    page.click("button[data-action='intake.done']")
    page.wait_for_selector("body[data-screen='deck']")
    while page.locator("button[data-action='deck.keep']").count():
        page.click("button[data-action='deck.keep']")
    page.click("button[data-action='plan.make']")
    page.wait_for_selector("body[data-screen='path']")
    page.click("button[data-action='plan.all']")
    g = next(g for g in pics["diagrams"] if g["step"] == "edu-529-what")
    step = page.locator("#edu-529-what")
    if step.count() and step.locator(".more-text").count() == 0:
        step.locator("button[data-action='step.more']").click()
    # The panels are blob URLs that finish loading after the click (R4.100):
    # wait for them, then check, so a panel that never loads still fails.
    if step.count():
        try:
            page.wait_for_function(
                "() => { const i = [...document.querySelectorAll('#edu-529-what .diagram img')];"
                " return i.length > 0 && i.every(x => x.complete); }", timeout=5000)
        except Exception:
            pass
    loaded = step.locator(".diagram img").evaluate_all(
        "imgs => imgs.length > 0 && imgs.every(i => i.complete && i.naturalWidth > 0 && i.alt === '')") if step.count() else False
    check(loaded and step.locator(".frame-caption").all_inner_texts() == [f["caption"] for f in g["panels"]],
          "the 529 step opens its diagram, each panel loaded and captioned")

    # T26 (R4.19): new goals on the Your answers tab, and the Swipe tab waits
    # for a new deal instead of going on with the old deck.
    fresh(page)
    answer(page)
    page.click("button[data-action='deck.keep']")
    page.click("button[data-action='deck.done']")
    page.click("button[data-action='plan.make']")
    page.wait_for_selector("body[data-screen='path']")
    page.locator("button[data-action='screen.show']", has_text=STRINGS["nav.intake"]).click()
    page.wait_for_selector("body[data-screen='intake']")
    swipe = page.locator("button[data-action='screen.show']", has_text=STRINGS["nav.deck"])
    check(swipe.is_enabled(), "before any change the Swipe tab still opens the deck")
    for g in ["investing", "job", "business", "money"]:
        page.click(f"#option-goals-{g}")
    check(swipe.is_disabled(), "after new goals the Swipe tab waits for a new deal")
    check(page.get_by_text(STRINGS["intake.changed"]).count() == 1, "the answers screen says to deal again")
    page.click("button[data-action='intake.done']")
    page.wait_for_selector("body[data-screen='deck']")
    tabs = page.evaluate("() => [...document.querySelectorAll('.deck-tab')].map(t => t.innerText.trim())")
    check("Investing" not in tabs and swipe.is_enabled(),
          f"dealt again without the ZIP code, the decks fit the new goals {tabs}")
    want = STRINGS["deck.for"].split("{goals}")[0]
    check(page.locator("#card .line", has_text=want).count() == 1, "the card says which goals it fits")

    # T27: the seventh question. One optional pick per goal; a pick deals
    # its pathway first.
    fresh(page)
    page.fill("#input-age", "16")
    page.fill("#input-money", "500")
    page.fill("#input-zip", "27601")
    check(page.locator("#field-prefs").count() == 0, "no goal picked, no seventh question")
    guarded = "() => typeof window.onbeforeunload === 'function'"
    check(page.evaluate(guarded), "with answers typed, leaving the page asks first (R4.27)")
    page.click("#option-goals-job")
    check(page.get_by_text(STRINGS["intake.prefs.label"]).count() == 1, "picking a goal asks the seventh question")
    check(page.get_by_text(STRINGS["intake.prefs.hint"]).count() == 1, "the seventh question says it can be skipped")
    page.click("#option-pref-job-job-resume")
    check(page.get_attribute("#option-pref-job-job-resume", "aria-pressed") == "true", "a pick shows as pressed")
    page.click("#option-pref-job-job-find")
    check(page.get_attribute("#option-pref-job-job-resume", "aria-pressed") == "false"
          and page.get_attribute("#option-pref-job-job-find", "aria-pressed") == "true", "a second pick replaces the first")
    page.click("#option-pref-job-job-resume")
    page.click("#option-time_frame-few")
    page.click("#option-experience-new")
    page.click("button[data-action='intake.done']")
    page.wait_for_selector("body[data-screen='deck']")
    resume = next(p for p in PATHWAYS if p["id"] == "job-resume")["title"]
    check(card_heading(page) == resume, f"the pick's pathway is dealt first ({card_heading(page)!r})")
