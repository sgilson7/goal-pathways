"""Goal Pathways in a real browser, run by check.py in every engine.

check.py has already loaded the page, waited for ready, and let it idle.
Expected values are worked out by hand from the data files and the brief
(C4), never copied from the tool's own output:

- The mockups' user (16, $500, 27601, investing and a job, one to five years,
  new) is dealt the investing deck first; its first card is inv-learn,
  "Learn the big ideas first", and its second is inv-start, "Open an account
  and start small" (data/pathways.json; worked in crates/core/tests/app.rs).
- A swipe, a button and an arrow key each move to that second card.
- After ready, the page makes no request at all (the privacy kit), and the
  only thing left in storage is the saves kit's one key, holding ids.
"""

import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
STRINGS = json.loads((ROOT / "data" / "strings.json").read_text())
FIRST = "Learn the big ideas first"
SECOND = "Open an account and start small"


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


def card_heading(page):
    return page.inner_text("#card h2")


def fresh(page):
    page.evaluate("() => localStorage.clear()")
    page.reload()
    page.wait_for_selector("body[data-ready='true']", state="attached")


def run(page, check, engine):
    requests = []
    # A blob: URL is a clip the page already holds in memory (fetched at
    # start-up, R3.16): reading it sends nothing over the network, as
    # check.py's same_origin already counts it. Every other request counts.
    page.on("request", lambda r: None if r.url.startswith("blob:") else requests.append(r.url))

    check(page.inner_text("#title") == STRINGS["app.title"], "the title from data/strings.json is drawn")
    check(page.get_attribute("body", "data-screen") == "intake", "the intake screen is shown first")
    check(page.locator(".field").count() == 6, "six questions are asked")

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
    page.click("button[data-action='deck.keep']")
    check(card_heading(page) == SECOND, "the Keep button does the same as the arrow")

    fresh(page)
    answer(page)
    box = page.locator("#card").bounding_box()
    y = box["y"] + box["height"] / 2
    x = box["x"] + box["width"] / 2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 60, y, steps=4)
    page.mouse.move(x + 200, y, steps=4)
    page.mouse.up()
    check(card_heading(page) == SECOND, "a swipe right does the same as the button")

    page.keyboard.press("ArrowLeft")
    check(card_heading(page) != SECOND, "the left arrow skips the card")

    # The side chat quotes a passage and rebuilds the path around its topic.
    page.fill("#ask", "help walk me through this pathway but build it around investing and explaining how to invest")
    page.keyboard.press("Enter")
    quote = page.locator("#chat blockquote").first.inner_text()
    sources = json.loads((ROOT / "data" / "sources.json").read_text())["texts"]
    check(any(quote in t for t in sources.values()), "the chat's quote is in a saved source, word for word")

    page.click("nav button >> nth=2")
    page.wait_for_selector("body[data-screen='path']")
    check(page.locator("#path .item.step").count() > 0, "your path lists steps")
    check(page.get_by_text(STRINGS["path.lose"]).count() >= 1, "the path says any investment can lose value")
    # An explainer's clip waits beside its step until pressed, then plays.
    fig = page.locator("#path figure.clip.inline").first
    idle = fig.locator("video").evaluate("v => v.paused && !v.getAttribute('src')")
    check(idle, "an explainer clip waits until it is pressed")
    fig.click()
    check(fig.locator("video").evaluate("v => !!v.getAttribute('src')"), "pressing an explainer plays it")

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
    fetched = {u.split("/", 3)[3].split("?")[0] for u in requests if "/media/" in u}
    check(fetched == every, f"every clip loads at start, the same for anyone ({len(fetched)} of {len(every)} files)")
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
