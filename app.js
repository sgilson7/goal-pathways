// The page draws what the core returns and decides nothing.
//
// The core describes the screen (its tabs, panels, fields, cards, chat and
// the glossary's definitions), and this file builds the DOM from that
// description. Every button, key, swipe and keystroke goes back through
// `app.act(name, value)`, the core's one door. What to store, download,
// print, play or focus also comes from the core. (After Peter's Mandible.)
import init, { App } from "./pkg/tool_shim.js?v=b5c1d3b36064";
import * as store from "./save/store.js?v=b5c1d3b36064";

const el = (id) => document.getElementById(id);
const make = (tag, text, cls) => {
  const node = document.createElement(tag);
  if (text !== undefined && text !== null) node.textContent = text;
  if (cls) node.className = cls;
  return node;
};

// A line icon from the core: path data on a 24 by 24 grid, one stroke.
const SVG = "http://www.w3.org/2000/svg";
function icon(paths, cls) {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("class", "icon" + (cls ? " " + cls : ""));
  paths.forEach((d) => {
    const path = document.createElementNS(SVG, "path");
    path.setAttribute("d", d);
    svg.append(path);
  });
  return svg;
}

let app = null;
let ui = null;
let hints = [];

function send(name, value) {
  draw(JSON.parse(app.act(name, value === undefined ? "" : value)));
}

// A label whose text is a glossary term shows the definition on hover.
function mark(node) {
  const hint = hints.find((h) => h.term === node.textContent);
  if (hint) {
    node.dataset.term = hint.term;
    node.title = hint.definition;
  }
}

function button(a, cls) {
  if (a.name === "link") {
    // Leaves the app only on a tap, with no referrer (GP-Q23 A).
    const link = make("a", a.label, cls || "button");
    link.href = a.value;
    link.target = "_blank";
    link.rel = "noopener noreferrer";
    link.referrerPolicy = "no-referrer";
    return link;
  }
  const b = make("button", a.label, cls);
  b.type = "button";
  if (a.icon && a.icon.length) b.prepend(icon(a.icon));
  b.disabled = !a.enabled;
  b.dataset.action = a.name;
  if (a.current) b.setAttribute("aria-current", "page");
  b.addEventListener("click", () => send(a.name, a.value));
  return b;
}

function field(f) {
  const box = make("div", null, "field");
  box.id = "field-" + f.id;
  if (f.icon && f.icon.length) {
    // The question's icon (P46), in a tile beside it.
    box.classList.add("asked");
    const tile = make("span", null, "q-icon");
    tile.append(icon(f.icon));
    box.append(tile);
  }
  const label = make(f.kind === "text" || f.kind === "words" ? "label" : "p", f.label, "label");
  box.append(label);
  if (f.kind === "heading") {
    // A question's heading over the fields that answer it (T27).
    if (f.hint) box.append(make("p", f.hint, "hint"));
    return box;
  }
  if (f.kind === "words") {
    // The goal box (GP-Q28 A): what's typed goes to the core as it's typed;
    // the button asks the core to match it.
    const area = make("textarea");
    area.id = "input-" + f.id;
    label.htmlFor = area.id;
    area.value = f.value || "";
    area.autocomplete = "off";
    area.addEventListener("input", () => send(f.action, area.value));
    box.append(area);
    if (f.hint) box.append(make("p", f.hint, "hint"));
    if (f.button) box.append(button(f.button, "find-goals"));
    if (f.note) {
      const note = make("p", f.note, "note");
      note.setAttribute("role", "status");
      box.append(note);
    }
    return box;
  }
  if (f.kind === "text") {
    const input = make("input");
    input.id = "input-" + f.id;
    label.htmlFor = input.id;
    input.value = f.value || "";
    input.autocomplete = "off";
    if (f.inputmode) input.inputMode = f.inputmode;
    input.addEventListener("input", () => send(f.action, input.value));
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") send("intake.done", "");
    });
    box.append(input);
  } else {
    const group = make("div", null, f.options.some((o) => o.icon && o.icon.length) ? "options tiles" : "options");
    group.setAttribute("role", "group");
    group.setAttribute("aria-label", f.label);
    f.options.forEach((o) => {
      const b = make("button", o.label, o.icon && o.icon.length ? "option tile" : "option");
      b.type = "button";
      if (o.icon && o.icon.length) b.prepend(icon(o.icon));
      b.id = "option-" + f.id + "-" + o.value;
      b.setAttribute("aria-pressed", o.on ? "true" : "false");
      b.addEventListener("click", () => send(f.action, o.value));
      group.append(b);
    });
    box.append(group);
  }
  if (f.hint) box.append(make("p", f.hint, "hint"));
  if (f.error) {
    const err = make("p", f.error, "error");
    err.setAttribute("role", "alert");
    box.append(err);
  }
  return box;
}

// A picture Astra drew (T55). The core says which and where; it carries no
// words a reader needs, so it has none (alt=""). Its shape comes from the
// core, so the page doesn't move as it loads, and each picture keeps one
// element from draw to draw: drawn again, a new one would start with no size
// and the page would move under the reader (R4.86).
const drawn = new Map();
function art(pic, cls) {
  const key = pic.file + " " + cls;
  const kept = drawn.get(key);
  if (kept && kept.src) return kept;
  const img = make("img", null, "art " + cls);
  const url = pictures.get(pic.file);
  if (url) img.src = url;
  else img.dataset.src = pic.file;
  img.alt = "";
  img.width = pic.w;
  img.height = pic.h;
  img.style.aspectRatio = pic.w + " / " + pic.h;
  img.draggable = false;
  drawn.set(key, img);
  return img;
}

// A step's diagram (T55): its panels in reading order, each with a caption
// taken from the step's own words.
function diagram(g) {
  const list = make("ol", null, "diagram");
  g.panels.forEach((f) => {
    const li = make("li");
    li.append(art({ file: f.file, w: g.w, h: g.h }, "frame"), make("span", f.caption, "frame-caption"));
    list.append(li);
  });
  return list;
}

// What each of a step's buttons looks like; what they do is the core's.
const stepButton = { "plan.done": "tick", "step.more": "more", "source.open": "small" };

// One bar: the core gives its length and fill in whole percent, and the
// words beside it (T29's chart, P46's progress through the questions).
function barRow(b) {
  const row = make("div", null, "bar-row");
  if (b.label) row.append(make("span", b.label, "bar-label"));
  const track = make("span", null, "bar-track");
  const bar = make("span", null, "bar");
  bar.style.width = b.width + "%";
  const fill = make("span", null, "bar-fill");
  fill.style.width = b.filled + "%";
  bar.append(fill);
  track.append(bar);
  track.setAttribute("aria-hidden", "true");
  row.append(track, make("span", b.text, "bar-text"));
  return row;
}

function item(it) {
  const li = make("li", null, "item " + it.kind);
  li.id = it.id;
  if (it.done) li.classList.add("done");
  if (it.picture) {
    // A plan group's picture (T55) takes the place of its line icon.
    const pic = make("span", null, "pic art-pic");
    pic.append(art(it.picture, "badge"));
    li.append(pic);
  } else if (it.icon && it.icon.length) {
    // A step's picture (GP-Q34 A), its number in the corner.
    const pic = make("span", null, "pic");
    pic.append(icon(it.icon));
    if (it.number && it.kind === "step") pic.append(make("span", it.number, "num"));
    li.append(pic);
  } else if (it.number) li.append(make("span", it.number, "num"));
  const body = it.picture || (it.icon && it.icon.length) ? make("div", null, "body") : li;
  if (body !== li) li.append(body);
  if (it.badge) body.append(make("span", it.badge, "badge"));
  if (it.heading) body.append(make(it.kind === "group" ? "h3" : it.kind === "pathway" ? "h4" : "strong", it.heading, "item-heading"));
  if (it.text) body.append(make("p", it.text, "item-text"));
  if (it.quote) body.append(make("blockquote", it.quote));
  if (it.caution) body.append(make("p", it.caution, "caution"));
  if (it.helper) body.append(make("p", it.helper, "helper"));
  // A step's full text is the app's own words, so it comes before the
  // source it rests on and isn't styled like a quotation (P29).
  if (it.more) body.append(make("p", it.more, "more-text"));
  if (it.diagram) body.append(diagram(it.diagram));
  if (it.cite) body.append(make("p", it.cite, "cite"));
  if (it.note) body.append(make("p", it.note, "note"));
  if (it.bars && it.bars.length) {
    // The plan at a glance (T29): the core gives each bar's length and fill
    // in whole percent, and the words beside it.
    const chart = make("div", null, "bars");
    it.bars.forEach((b) => chart.append(barRow(b)));
    body.append(chart);
  }
  if (it.clip) body.append(clipBox(it.clip, true));
  if (it.actions && it.actions.length) {
    const row = make("div", null, "row");
    it.actions.forEach((a) => {
      const b = button(a, it.kind === "step" ? stepButton[a.name] || "small" : "small");
      if (a.name === "plan.done") {
        // A round tick; its words stay for screen readers and on hover.
        b.setAttribute("aria-label", a.label);
        b.title = a.label;
        b.setAttribute("aria-pressed", it.done ? "true" : "false");
        b.textContent = "";
        if (a.icon && a.icon.length) b.append(icon(a.icon));
        li.append(b);
        return;
      }
      if (a.name === "step.more") b.setAttribute("aria-expanded", a.current ? "true" : "false");
      row.append(b);
    });
    if (row.childElementCount) body.append(row);
  }
  return li;
}

// Each clip is rendered in the page's light and dark schemes; the page picks
// the one its colours are in.
const darkScheme = window.matchMedia("(prefers-color-scheme: dark)");
function clipBox(c, inline) {
  const fig = make("figure", null, "clip");
  if (c.file) {
    const dark = darkScheme.matches && c.file_dark;
    const video = make("video");
    video.muted = true;
    video.playsInline = true;
    video.setAttribute("aria-hidden", "true");
    video.dataset.src = dark ? c.file_dark : c.file;
    const still = media.get(dark ? c.still_dark : c.still);
    if (still) video.poster = still;
    fig.append(video);
    // A clip beside a step or a section plays when pressed: a tap, a click,
    // or Enter or Space once it has focus. The caption names it.
    if (inline) {
      fig.classList.add("inline");
      fig.tabIndex = 0;
      fig.setAttribute("role", "button");
      fig.addEventListener("click", () => play(video));
      fig.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          play(video);
        }
      });
    }
  }
  fig.append(make("figcaption", c.words));
  return fig;
}

// Clips are fetched whole into blobs (Cyber Academy's lesson, R2.3), every
// one of them, at start-up, after the first draw and before the page says it
// is ready. Fetching a clip
// only when it plays would tell the server which card or topic someone is on;
// fetched all at once, every visitor's requests are the same (R3.16). The
// paths are variables, so build.sh leaves them alone (R1.32).
const media = new Map();
async function preload(clipsText) {
  const dark = darkScheme.matches;
  const paths = [];
  JSON.parse(clipsText).clips.forEach((c) => {
    const file = dark && c.file_dark ? c.file_dark : c.file;
    const still = dark && c.still_dark ? c.still_dark : c.still;
    if (file) paths.push(file, still);
  });
  // Each clip is ready to play as soon as it arrives; the page is already
  // drawn and in use by then.
  await Promise.all(
    paths.map((p) =>
      fetch(p)
        .then((r) => r.blob())
        .then((b) => media.set(p, URL.createObjectURL(b)))
        .catch(() => null),
    ),
  );
}

// Astra's pictures (T55) load the same way: every one at start-up, in the
// order pictures.json lists them, so no request says which card or step
// someone is on (R3.16). A picture drawn before its file arrives is filled
// in when it does; its size is already set, so nothing moves.
const pictures = new Map();
async function preloadPictures(text) {
  const d = JSON.parse(text);
  const paths = d.pictures.map((p) => p.file);
  d.diagrams.forEach((g) => g.panels.forEach((f) => paths.push(f.file)));
  await Promise.all(
    paths.map((p) =>
      fetch(p)
        .then((r) => r.text())
        .then((svg) => {
          const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
          pictures.set(p, url);
          document.querySelectorAll("img[data-src]").forEach((img) => {
            if (img.dataset.src !== p) return;
            img.src = url;
            delete img.dataset.src;
          });
        })
        .catch(() => null),
    ),
  );
}

const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
function play(video) {
  if (reduced.matches) return;
  const url = media.get(video.dataset.src);
  if (!url) return;
  video.src = url;
  video.play().catch(() => {});
}

function swipeable(card, swipe) {
  let startX = null;
  let dx = 0;
  card.addEventListener("pointerdown", (e) => {
    if (e.target.closest("button, a")) return;
    startX = e.clientX;
    dx = 0;
    // A finger that slides off the card still lifts on it (the mobile kit's
    // M1). A refused capture throws, and a thrown listener is a console error.
    try {
      card.setPointerCapture(e.pointerId);
    } catch (err) {
      // The swipe still works while the finger stays on the card.
    }
  });
  card.addEventListener("pointermove", (e) => {
    if (startX === null) return;
    dx = e.clientX - startX;
    card.style.transform = "translateX(" + dx + "px) rotate(" + dx / swipe.px + "deg)";
  });
  // A lifted finger swipes; a cancelled one (the browser took it to scroll)
  // or a lost capture only puts the card back.
  const end = (counts) => () => {
    if (startX === null) return;
    startX = null;
    // A swipe that counts leaves the card where the finger let go, so it
    // flies off from there (T56); any other goes back to the middle.
    if (counts && dx > swipe.px) send(swipe.right, "");
    else if (counts && dx < -swipe.px) send(swipe.left, "");
    else card.style.transform = "";
  };
  card.addEventListener("pointerup", end(true));
  card.addEventListener("pointercancel", end(false));
  card.addEventListener("lostpointercapture", end(false));
}

function panel(p) {
  const box = make("section", null, "panel " + p.kind);
  box.id = p.id;
  if (p.toggle) {
    // The side chat's sheet on a phone (GP-Q16 A); a wide screen hides it.
    const t = button(p.toggle, "sheet-toggle");
    t.id = "sheet-toggle";
    t.setAttribute("aria-expanded", p.open ? "true" : "false");
    t.setAttribute("aria-controls", p.id);
    box.append(t);
  }
  if (p.picture) box.append(art(p.picture, "top"));
  if (p.tabs && p.tabs.length) {
    // Where the user is among the decks: shown, not pressed.
    const tabs = make("div", null, "tabs");
    p.tabs.forEach((t) => {
      const tab = make("span", t.label, "deck-tab");
      if (t.icon && t.icon.length) tab.prepend(icon(t.icon));
      if (t.current) tab.setAttribute("aria-current", "step");
      tabs.append(tab);
    });
    box.append(tabs);
  }
  if (p.icon && p.icon.length) {
    const pic = make("div", null, "card-pic");
    pic.append(icon(p.icon));
    box.append(pic);
  }
  if (p.aside) box.append(art(p.aside, "aside"));
  if (p.heading) box.append(make("h2", p.heading));
  if (p.text) box.append(make("p", p.text, "lead"));
  if (p.progress) {
    const prog = barRow(p.progress);
    prog.classList.add("progress");
    prog.id = "progress";
    box.append(prog);
  }
  (p.lines || []).forEach((l) => box.append(make("p", l, "line")));
  if (p.clip) box.append(clipBox(p.clip, true));
  if (p.fields) p.fields.forEach((f) => box.append(field(f)));
  if (p.viewer) {
    const pre = make("div", null, "viewer-text");
    pre.id = "viewer-text";
    pre.tabIndex = 0;
    pre.append(document.createTextNode(p.viewer.before));
    if (p.viewer.label) pre.append(make("span", p.viewer.label, "mark-label"));
    if (p.viewer.mark) {
      const m = make("mark", p.viewer.mark);
      m.id = "mark";
      m.tabIndex = -1;
      pre.append(m);
    }
    pre.append(document.createTextNode(p.viewer.after));
    box.append(pre);
  }
  if (p.items && p.items.length) {
    const list = make(p.kind === "chat" ? "ol" : "ul", null, "items");
    if (p.kind === "chat") list.setAttribute("aria-live", "polite");
    p.items.forEach((it) => list.append(item(it)));
    box.append(list);
  }
  const actionRow = () => {
    if (!(p.actions && p.actions.length)) return;
    if (p.actions_label) box.append(make("p", p.actions_label, "actions-label"));
    const row = make("div", null, "row actions");
    const look = { "deck.keep": "keep", "deck.skip": "skip", "deck.done": "done-swiping", "plan.make": "primary", "deck.back": "" };
    p.actions.forEach((a) => row.append(button(a, look[a.name] || "")));
    box.append(row);
  };
  // The chat's suggestions sit above its box, as in the mockup.
  if (p.kind === "chat") actionRow();
  if (p.input) {
    const row = make("div", null, "ask");
    const input = make("input");
    input.id = "ask";
    input.placeholder = p.input.placeholder;
    input.setAttribute("aria-label", p.input.label);
    const go = make("button", p.input.button);
    go.type = "button";
    go.addEventListener("click", () => send(p.input.name, input.value));
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") send(p.input.name, input.value);
    });
    row.append(input, go);
    box.append(row);
  }
  if (p.kind !== "chat") actionRow();
  if (p.foot) box.append(make("p", p.foot, "foot"));
  if (p.foot_picture) box.append(art(p.foot_picture, "strip"));
  return box;
}

// Large text (P32): when the Skip and Keep bar, pinned under the card, would
// take more of the screen than it leaves for the card, it scrolls with the
// card instead, and the step icons shrink. Measured, so it follows any text size.
function largeText(card) {
  const bar = card.querySelector(".actions");
  card.toggleAttribute("data-large", !!bar && bar.offsetHeight > innerHeight - bar.offsetHeight);
}
addEventListener("resize", () => { const c = el("card"); if (c) largeText(c); });

// A kept or skipped card leaves the way it went (T56), in place of a clip
// over the screen: a copy of the old card stays where it was, over the new
// one, and slides off. The core says which way, how far, how much it turns
// and how long. With Reduce Motion it just goes.
function fling(f) {
  const old = el("card");
  if (!f || !old || reduced.matches) return;
  // Measured where it rests; the copy keeps where the finger left it.
  const moved = old.style.transform;
  old.style.transform = "";
  const r = old.getBoundingClientRect();
  const ghost = old.cloneNode(true);
  ghost.style.transform = moved;
  ghost.removeAttribute("id");
  // A picture of the card, not a second one: no ids and nothing to press.
  ghost.querySelectorAll("[id]").forEach((n) => n.removeAttribute("id"));
  ghost.querySelectorAll("[data-action]").forEach((n) => n.removeAttribute("data-action"));
  ghost.classList.add("fling");
  ghost.setAttribute("aria-hidden", "true");
  ghost.inert = true;
  ghost.style.left = r.left + "px";
  ghost.style.top = r.top + "px";
  ghost.style.width = r.width + "px";
  ghost.style.height = r.height + "px";
  document.body.append(ghost);
  void ghost.offsetWidth;
  ghost.style.transition = "transform " + f.ms + "ms ease-in";
  ghost.style.transform = "translateX(" + f.x + "vw) rotate(" + f.deg + "deg)";
  setTimeout(() => ghost.remove(), f.ms);
}

function draw(result) {
  if (result.error) {
    el("message").textContent = result.error;
    return;
  }
  const focusId = document.activeElement && document.activeElement.id;
  const caret = document.activeElement && document.activeElement.selectionStart;
  // Where the page was scrolled: drawing again keeps it (R4.86). WebKit
  // doesn't focus a tapped button, and with nothing to focus again it went
  // back to the top on every press.
  const top = scrollY;
  ui = result.ok;
  hints = ui.hints;
  document.title = ui.title;
  el("title").textContent = ui.title;
  el("tagline").textContent = ui.tagline;
  el("nav").replaceChildren(...ui.nav.map((a) => button(a, "tab")));
  const main = ui.panels.filter((p) => p.kind !== "chat").map(panel);
  const side = ui.panels.filter((p) => p.kind === "chat").map(panel);
  fling(ui.fling);
  el("panels").replaceChildren(...main);
  el("side").replaceChildren(...side);
  el("side").hidden = side.length === 0;
  el("side").dataset.open = ui.panels.some((p) => p.kind === "chat" && p.open) ? "true" : "false";
  document.querySelectorAll("#panels h2, #panels button, #panels .badge").forEach(mark);
  el("message").textContent = ui.message || "";
  document.body.dataset.screen = ui.screen;
  const card = el("card");
  if (card && ui.swipe) swipeable(card, ui.swipe);
  if (card) largeText(card);
  showClip(ui.clip);
  showConfetti(ui.confetti);
  if (ui.download) store.saveFile(ui.download.name, ui.download.text, ui.download.kind);
  if (ui.store) store.write(ui.store);
  if (ui.forget) store.forget();
  if (ui.keep_refused) store.keepRefused(ui.keep_refused);
  if (ui.print) window.print();
  // Answers are never stored (GP-Q6 B), so while there are any, leaving the
  // page asks first; the core says when (R4.27). Phones may not ask.
  window.onbeforeunload = ui.guard ? (e) => { e.preventDefault(); e.returnValue = ""; } : null;
  // Keep typing where it was: the form is drawn again on every keystroke.
  const again = focusId && el(focusId);
  if (again && !ui.focus) {
    again.focus({ preventScroll: true });
    if (caret !== null && caret !== undefined && again.setSelectionRange) again.setSelectionRange(caret, caret);
  }
  if (!ui.focus) {
    if (scrollY !== top) scrollTo(scrollX, top);
  } else {
    const target = el(ui.focus);
    if (target) {
      if (!target.hasAttribute("tabindex") && !/^(INPUT|BUTTON|A)$/.test(target.tagName)) target.tabIndex = -1;
      target.focus({ preventScroll: true });
      target.scrollIntoView({ block: "nearest", behavior: reduced.matches ? "auto" : "smooth" });
    }
  }
}

// Confetti when a plan is finished (P47, T52): the core says where each
// piece lands, when it starts and its colour; the page only draws them.
// Under reduced motion they appear where they land and fade, without falling.
function showConfetti(pieces) {
  let layer = el("confetti");
  if (!layer) {
    layer = make("div", null, "confetti");
    layer.id = "confetti";
    layer.setAttribute("aria-hidden", "true");
    document.body.append(layer);
  }
  layer.replaceChildren(...(pieces || []).map(([x, y, delay, colour]) => {
    const bit = make("i", null, "c" + colour);
    bit.style.setProperty("--x", x + "%");
    bit.style.setProperty("--y", y + "%");
    bit.style.setProperty("--delay", delay + "ms");
    return bit;
  }));
}

// A clip the core asks for plays once over the screen; its words show in a
// status line, and alone under reduced motion (GP-Q24 A).
function showClip(c) {
  const box = el("clip");
  box.hidden = !c;
  if (!c) return;
  box.replaceChildren(clipBox(c));
  box.hidden = false;
  const video = box.querySelector("video");
  if (video) {
    video.addEventListener("ended", () => (box.hidden = true));
    play(video);
  }
}

document.addEventListener("keydown", (e) => {
  if (!ui || !ui.keys) return;
  if (e.target.closest && e.target.closest("input, textarea")) return;
  const k = ui.keys.find((x) => x.key === e.key);
  if (k) {
    e.preventDefault();
    send(k.name, k.value);
  }
});

async function main() {
  await init();
  const names = ["strings", "intake", "zip3", "library", "sources", "pathways", "topics", "words", "embed", "about", "blind", "clips", "criteria", "look", "goal_set", "offtopic", "pictures"];
  const texts = await Promise.all([
    fetch("data/strings.json?v=b5c1d3b36064"),
    fetch("data/intake.json?v=b5c1d3b36064"),
    fetch("data/zip3.json?v=b5c1d3b36064"),
    fetch("data/library.json?v=b5c1d3b36064"),
    fetch("data/sources.json?v=b5c1d3b36064"),
    fetch("data/pathways.json?v=b5c1d3b36064"),
    fetch("data/topics.json?v=b5c1d3b36064"),
    fetch("data/words.json?v=b5c1d3b36064"),
    fetch("data/embed.json?v=b5c1d3b36064"),
    fetch("data/about.json?v=b5c1d3b36064"),
    fetch("data/blind.json?v=b5c1d3b36064"),
    fetch("data/clips.json?v=b5c1d3b36064"),
    fetch("data/criteria.json?v=b5c1d3b36064"),
    fetch("data/look.json?v=b5c1d3b36064"),
    fetch("data/goal_set.json?v=b5c1d3b36064"),
    fetch("data/offtopic.json?v=b5c1d3b36064"),
    fetch("data/pictures.json?v=b5c1d3b36064"),
  ].map((p) => p.then((r) => r.text())));
  const bundle = {};
  names.forEach((n, k) => (bundle[n] = texts[k]));
  const glossary = await (await fetch("data/glossary.md?v=b5c1d3b36064")).text();
  app = new App(JSON.stringify(bundle), glossary);
  draw(JSON.parse(app.ui()));
  const kept = store.read();
  if (kept) send("save.load", kept);
  // The page is drawn and usable first; the clips load after it (P13: on a
  // phone's network they are a third of the first visit). Which clips load,
  // and in what order, is the same for anyone whatever they press meanwhile,
  // so the fetches still name no card or topic (R3.16). A clip asked for
  // before it has loaded is skipped, as under reduced motion. Ready waits for
  // all of them, so the privacy check's "no request after ready" still holds.
  await Promise.all([preloadPictures(bundle.pictures), preload(bundle.clips)]);
  document.body.dataset.ready = "true";
}

main();
