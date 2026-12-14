"""The Astra kit's round trip (tools/astra/rewrite.py, P22), on a copy of the data.

    python3 tests/astra_check.py

Each case edits a fresh kit the way Astra might and checks what `in` does with
it. Ported from the SI Challenge lesson's tests/astra_check.py, with cases for
what this app adds: a step written into every copy, the word caps, line
breaks, and the sources' own words, which can't be changed (R4.9).
"""
import io
import re
import shutil
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "astra"))
import rewrite  # noqa: E402

PASS, FAIL = ["true"], ["false"]  # stand-ins for the core's copy tests


def quiet(f, *a, **k):
    with redirect_stdout(io.StringIO()) as out:
        r = f(*a, **k)
    return r, out.getvalue()


class Kit(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        shutil.copytree(ROOT / "data", self.tmp / "data")
        shutil.copytree(ROOT / "sources", self.tmp / "sources")
        (self.tmp / "crates" / "core" / "src").mkdir(parents=True)
        shutil.copy2(ROOT / "crates" / "core" / "src" / "pathways.rs", self.tmp / "crates" / "core" / "src")
        self.kit = self.tmp / "kit.md"
        quiet(rewrite.main, ["out", str(self.kit)], root=self.tmp, lint=PASS)

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def snapshot(self):
        return {p.relative_to(self.tmp): p.read_bytes() for p in sorted(self.tmp.rglob("*")) if p.is_file()
                and p != self.kit}

    def line(self, cid):
        line = next(x for x in self.kit.read_text().splitlines() if x.startswith(f"[{cid} "))
        return line, line.split("] ", 1)[1]

    def rewrite(self, cid, new):
        line, text = self.line(cid)
        whole = self.kit.read_text()
        self.assertEqual(whole.count(line), 1, line)
        self.kit.write_text(whole.replace(line, line[: len(line) - len(text)] + new))

    def back(self, lint=PASS):
        return quiet(rewrite.main, ["in", str(self.kit)], root=self.tmp, lint=lint)

    def refused(self, *needles):
        before = self.snapshot()
        r, out = self.back()
        self.assertEqual(r, 1, out)
        for n in needles:
            self.assertIn(n, out)
        self.assertEqual(self.snapshot(), before, "nothing written")

    def test_an_unchanged_kit_leaves_every_file_byte_for_byte(self):
        before = self.snapshot()
        r, out = self.back()
        self.assertEqual(r, 0, out)
        self.assertEqual(self.snapshot(), before)

    def test_a_step_lands_in_every_copy_and_nowhere_else(self):
        # inv-what-index is on two pathway cards and in the index-funds topic.
        paths = (self.tmp / "data" / "pathways.json").read_text()
        topics = (self.tmp / "data" / "topics.json").read_text()
        self.assertEqual(paths.count('"headline": "What\'s an index fund?"'), 2)
        self.assertEqual(topics.count('"headline": "What\'s an index fund?"'), 1)
        before = self.snapshot()
        self.rewrite("step.inv-what-index.headline", "Index funds in one line")
        r, out = self.back()
        self.assertEqual(r, 0, out)
        self.assertIn("in 3 places", out)
        after = self.snapshot()
        changed = {k for k in after if after[k] != before[k]}
        self.assertEqual(changed, {Path("data/pathways.json"), Path("data/topics.json")})
        for name, n in (("pathways", 2), ("topics", 1)):
            old, new = before[Path(f"data/{name}.json")].decode(), after[Path(f"data/{name}.json")].decode()
            self.assertEqual(new.count('"headline": "Index funds in one line"'), n)
            diff = [(a, b) for a, b in zip(old.splitlines(), new.splitlines()) if a != b]
            self.assertEqual(len(diff), n, diff)

    def test_a_list_item_lands_in_its_slot_and_the_layout_stays(self):
        self.rewrite("str.chat.try.0", "So what's an index fund?")
        before = (self.tmp / "data" / "strings.json").read_text()
        r, out = self.back()
        self.assertEqual(r, 0, out)
        after = (self.tmp / "data" / "strings.json").read_text()
        self.assertIn('"chat.try": ["So what\'s an index fund?", "What do fees cost me?"', after)
        self.assertEqual(len(before.splitlines()), len(after.splitlines()))

    def test_an_item_of_a_list_over_several_lines_lands_in_its_slot(self):
        # chat.found_topic is written one item a line in strings.json
        self.rewrite("str.chat.found_topic.1", "{publisher} explains {topic} like this.")
        before = (self.tmp / "data" / "strings.json").read_text()
        r, out = self.back()
        self.assertEqual(r, 0, out)
        after = (self.tmp / "data" / "strings.json").read_text()
        self.assertIn('  "chat.found_topic": [\n'
                      '    "Sounds like {topic}. Here\'s what {publisher} says.",\n'
                      '    "{publisher} explains {topic} like this.",\n', after)
        self.assertEqual(len(before.splitlines()), len(after.splitlines()))

    def test_losing_a_number_is_refused(self):
        line, text = self.line("str.intake.money.hint")
        self.assertIn("250", text)
        self.rewrite("str.intake.money.hint", text.replace("250 or ", ""))
        self.refused("str.intake.money.hint lost 250")

    def test_losing_a_placeholder_is_refused(self):
        self.rewrite("str.app.data_error", "The app's data can't be read.")
        self.refused("str.app.data_error lost {problem}")

    def test_losing_the_quote_marks_round_a_title_is_refused(self):
        self.rewrite("str.path.cite", "Source: {publisher}, {title}, read {read}")
        self.refused("str.path.cite lost “{title}”")

    def test_losing_a_line_break_is_refused(self):
        _line, text = self.line("str.path.file_head")
        self.assertIn("\\n\\n", text)
        self.rewrite("str.path.file_head", text.replace("\\n\\n", " ", 1))
        self.refused("str.path.file_head lost")

    def test_losing_lose_value_or_a_glossary_term_is_refused(self):
        self.rewrite("str.chat.lose", "Investments go down sometimes.")
        self.refused('lost the glossary term "lose value"', 'lost the glossary term "index fund"',
                     'lost the glossary term "ETF"')

    def test_a_headline_over_the_cores_word_cap_is_refused(self):
        self.rewrite("step.inv-what-index.headline", "So here is what an index fund is")
        self.refused("step.inv-what-index.headline is 8 words; it has room for 6")

    def test_a_kit_with_a_missing_entry_is_refused(self):
        line, _ = self.line("str.nav.deck")
        self.kit.write_text(self.kit.read_text().replace(line + "\n", ""))
        self.refused("missing: ['str.nav.deck']")

    def test_a_changed_source_line_in_the_kit_is_refused(self):
        whole = self.kit.read_text()
        old = "> These funds follow a passive investment strategy"
        self.assertEqual(whole.count(old), 1)
        self.kit.write_text(whole.replace(old, "> These funds just follow a passive investment strategy"))
        self.refused("a source's own words changed in the kit")

    def test_a_source_changed_since_the_kit_was_made_is_refused(self):
        saved = sorted((self.tmp / "sources").glob("*.txt"))[0]
        saved.write_text(saved.read_text() + " ")
        self.rewrite("str.nav.deck", "Swipe it")
        self.refused("the sources' words changed since this kit was made")

    def test_the_sources_and_input_words_are_not_entries(self):
        whole = self.kit.read_text()
        ids = [x.split(" ", 1)[0][1:] for x in whole.splitlines() if x.startswith("[")]
        self.assertFalse([i for i in ids if i.endswith("_asks") or ".simpler_asks." in i or ".more_asks." in i])
        self.assertNotIn("str.app.title", ids)
        self.assertFalse([i for i in ids if i.startswith(("library.", "source.", "blind."))])
        quote = "These funds follow a passive investment strategy"
        self.assertTrue(all(x.startswith(">") for x in whole.splitlines() if quote in x))

    def test_a_failed_copy_test_puts_every_file_back(self):
        before = self.snapshot()
        self.rewrite("str.nav.deck", "Swipe it")
        r, out = self.back(lint=FAIL)
        self.assertEqual(r, 1, out)
        self.assertIn("every file is back as it was", out)
        self.assertEqual(self.snapshot(), before)

    def test_notes_come_back_and_are_printed(self):
        self.kit.write_text(self.kit.read_text() + "The FAFSA step reads stiff to me.\n")
        r, out = self.back()
        self.assertEqual(r, 0, out)
        self.assertIn("The FAFSA step reads stiff to me.", out)

    def test_a_retitled_card_names_its_clip_to_render_again(self):
        self.rewrite("path.inv-learn.title", "Get the big ideas first")
        r, out = self.back()
        self.assertEqual(r, 0, out)
        self.assertIn("card-inv-learn", out)

    # A partial kit (R4.31): what's new or changed since an earlier kit, and the ids named.
    WANT = {"str.nav.deck", "str.nav.sources", "step.inv-what-index.headline", "str.nav.about"}

    def partial(self):
        """An "earlier" kit where two entries read differently and one wasn't there yet,
        then a partial kit since it, naming str.nav.about too; self.kit becomes the partial one."""
        old = self.tmp / "old.md"
        whole = self.kit.read_text()
        for cid in ("str.nav.deck", "step.inv-what-index.headline"):
            line, text = self.line(cid)
            whole = whole.replace(line, line[: len(line) - len(text)] + "Something else")
        line, _ = self.line("str.nav.sources")
        whole = whole.replace(line + "\n", "")
        old.write_text(whole)
        self.kit = self.tmp / "partial.md"
        r, out = quiet(rewrite.main, ["out", str(self.kit), "--since", str(old), "--also", "str.nav.about"],
                       root=self.tmp, lint=PASS)
        self.assertEqual(r, 0, out)

    def test_a_partial_kit_holds_only_whats_new_or_changed_and_the_ones_named(self):
        self.partial()
        ids = {x.split(" ", 1)[0][1:] for x in self.kit.read_text().splitlines() if x.startswith("[")}
        self.assertEqual(ids, self.WANT)
        self.assertIn("It holds only the 4 lines", self.kit.read_text())
        before = self.snapshot()
        r, out = self.back()
        self.assertEqual(r, 0, out)
        self.assertEqual(self.snapshot(), before)

    def test_a_partial_kits_rewrite_lands(self):
        self.partial()
        self.rewrite("str.nav.deck", "Swipe it")
        r, out = self.back()
        self.assertEqual(r, 0, out)
        self.assertIn('"nav.deck": "Swipe it"', (self.tmp / "data" / "strings.json").read_text())

    def test_a_partial_kit_that_lost_an_entry_is_refused(self):
        self.partial()
        line, _ = self.line("str.nav.about")
        self.kit.write_text(self.kit.read_text().replace(line + "\n", ""))
        self.refused("ids changed in a partial kit: it was written with 4 entries and has 3")

    def test_a_partial_kit_that_gained_an_entry_is_refused(self):
        self.partial()
        whole = self.kit.read_text()
        self.kit.write_text(whole.replace("\n## Notes for Sam", "[str.nav.path label ≤13 characters] Your plan\n\n## Notes for Sam"))
        self.refused("it was written with 4 entries and has 5")


class JudgeKit(unittest.TestCase):
    """The kit for judging the site under each track (tools/astra/judge.py, R4.35)."""

    def setUp(self):
        import judge
        self.judge = judge
        self.guide = judge.GUIDE.read_text().split("\n")
        self.kit = judge.kit()

    def test_every_rubric_line_in_the_kit_is_the_guidebooks_word_for_word(self):
        quoted = [l for l in self.kit.split("\n") if re.match(r"^ *\d+\| ?", l)]
        self.assertGreater(len(quoted), 300)
        for l in quoted:
            n, text = l.split("|", 1)
            self.assertEqual(text[1:] if text else "", self.guide[int(n) - 1].rstrip(), f"line {n}")

    def test_each_tracks_points_are_its_scoring_guides_and_add_up_to_100(self):
        # By hand from the guidebook's tables: II 10 10 20 15 15 10 10 10, I 15 10 20 20 15 10 10,
        # III(a) and III(b) 15 10 15 15 15 15 15.
        want = {"II": [10, 10, 20, 15, 15, 10, 10, 10], "I": [15, 10, 20, 20, 15, 10, 10],
                "IIIa": [15, 10, 15, 15, 15, 15, 15], "IIIb": [15, 10, 15, 15, 15, 15, 15]}
        for tid, _h, _n, (a, b), crit, _how in self.judge.TRACKS:
            table = [int(m[1]) for l in self.guide[a - 1:b] if len(l) > 90
                     for m in [re.search(r"\s{3,}(\d{1,2})$", l)] if m]
            self.assertEqual([pts for _name, pts in crit], table, tid)
            self.assertEqual(table, want[tid], tid)
            self.assertEqual(sum(table), 100, tid)

    def test_the_reply_form_has_one_entry_per_criterion(self):
        heads = re.findall(r"^#### (\w+)\.(\d+) (.+) \((\d+) points\)$", self.kit, re.M)
        want = [(tid, str(k), name, str(pts)) for tid, _h, _n, _s, crit, _how in self.judge.TRACKS
                for k, (name, pts) in enumerate(crit, 1)]
        self.assertEqual(heads, want)
        self.assertEqual(len(heads), 29)
        self.assertEqual(self.kit.count("- Total: of 100"), 4)

    def test_the_kit_in_review_is_up_to_date(self):
        self.assertEqual((ROOT / "review" / "astra" / "goal-pathways-judge-kit.md").read_text(), self.kit,
                         "run python3 tools/astra/judge.py review/astra/goal-pathways-judge-kit.md")



class JudgeKit2027(unittest.TestCase):
    """The kit for judging the site against the 2027 rubric (tools/astra/judge2027.py, R4.45)."""

    def setUp(self):
        import judge2027
        self.judge = judge2027
        self.guide = judge2027.GUIDE.read_text().split("\n")
        self.kit = judge2027.kit()

    def test_every_rubric_line_in_the_kit_is_the_2027_guidebooks_word_for_word(self):
        quoted = [l for l in self.kit.split("\n") if re.match(r"^ *\d+\| ?", l)]
        self.assertGreater(len(quoted), 250)
        for l in quoted:
            n, text = l.split("|", 1)
            self.assertEqual(text[1:] if text else "", self.guide[int(n) - 1].rstrip(), f"line {n}")

    def test_each_2027_tracks_points_are_its_scoring_guides_and_add_up_to_100(self):
        # By hand from the 2027 tables (pages 24 and 25): Standard 10 20 15 10 15 10 10 10,
        # Trailblazer 15 10 20 15 20 10 10.
        want = {"S": [10, 20, 15, 10, 15, 10, 10, 10], "T": [15, 10, 20, 15, 20, 10, 10]}
        for tid, _h, _r, (a, b), crit, _how in self.judge.TRACKS:
            table = [int(m[1]) for l in self.guide[a - 1:b] if len(l) > 60
                     for m in [re.search(r"\s{3,}(\d{1,2})$", l)] if m]
            self.assertEqual([pts for _name, pts in crit], table, tid)
            self.assertEqual(table, want[tid], tid)
            self.assertEqual(sum(table), 100, tid)

    def test_the_2027_reply_form_has_one_entry_per_criterion_and_the_eligibility_check(self):
        heads = re.findall(r"^#### (\w+)\.(\d+) (.+) \((\d+) points\)$", self.kit, re.M)
        want = [(tid, str(k), name, str(pts)) for tid, _h, _r, _s, crit, _how in self.judge.TRACKS
                for k, (name, pts) in enumerate(crit, 1)]
        self.assertEqual(heads, want)
        self.assertEqual(len(heads), 15)
        self.assertEqual(self.kit.count("- Total: of 100"), 2)
        self.assertEqual(self.kit.count("#### Eligibility check"), 1)

    def test_the_2027_kit_in_review_is_up_to_date(self):
        self.assertEqual((ROOT / "review" / "astra" / "goal-pathways-judge-kit-2027.md").read_text(), self.kit,
                         "run python3 tools/astra/judge2027.py review/astra/goal-pathways-judge-kit-2027.md")

if __name__ == "__main__":
    unittest.main(verbosity=1)
