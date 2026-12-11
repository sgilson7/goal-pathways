"""How the SI finds a passage (P12): code scene for explain-search.

A question is ranked against five passages two ways, by shared words and by
word meanings; the two rankings fold into one, and the top passage is the
quote. The passages are colours, not text, and the orders are an
illustration worked by hand with the fusion the core uses (retrieve.rs,
K = 60): words A B C D E, meanings B C A D E, together B A C D E. The labels
come from the scene file's params (clips.json).
"""
import numpy as np
from manim import Arrow, FadeIn, Rectangle, RoundedRectangle, VGroup

from stepscene import StepScene

PX = 100
COLOUR = {"A": "teal", "B": "helper", "C": "keep", "D": "bad", "E": "muted"}
WORDS, MEANING, BOTH = "ABCDE", "BCADE", "BACDE"
ROW, BAR, HEAD = 30, 90, 14


class Animation(StepScene):
    def column(self, order, x):
        return VGroup(*[Rectangle(width=BAR, height=20).set_fill(self.ink(COLOUR[c]), 1)
                        .set_stroke(self.ink("fg"), 2 * PX).move_to([x, 60 - k * ROW, 0]) for k, c in enumerate(order)])

    def head(self, text):
        """A column's heading, in lines of at most HEAD characters."""
        lines, line = [], ""
        for word in text.split():
            if line and len(line) + 1 + len(word) > HEAD:
                lines.append(line)
                line = word
            else:
                line = f"{line} {word}".strip()
        return VGroup(*[self.words(x, px=15, weight="bold") for x in lines + [line]]).arrange([0, -1, 0], buff=4)

    def construct(self):
        t = self.scene_data["params"]["texts"]
        ask = RoundedRectangle(width=110, height=60, corner_radius=14).set_fill(self.ink("card"), 1)
        ask.set_stroke(self.ink("fg"), 3 * PX).move_to([-235, 0, 0])
        ask_words = self.words(t["question"], px=14, weight="bold").move_to(ask)
        words, meaning = self.column(WORDS, -110), self.column(MEANING, 15)
        both = self.column(BOTH, 150)
        heads = VGroup(*[self.head(t[k]).next_to(col, [0, 1, 0], buff=14)
                         for k, col in (("words", words), ("meaning", meaning), ("both", both))])
        mark = Rectangle(width=BAR + 12, height=30).set_stroke(self.ink("fg"), 4 * PX).move_to(both[0])
        quote = self.words(t["quote"], px=15, weight="bold", colour="accent").next_to(mark, np.array([1, 0, 0]), buff=10)
        point = Arrow(ask.get_right(), words.get_left(), buff=8)
        point.set_stroke(self.ink("accent"), 3 * PX).set_fill(self.ink("accent"), 1)
        self.add(ask, ask_words, point)
        with self.step():
            self.play(FadeIn(words, lag_ratio=0.15), FadeIn(meaning, lag_ratio=0.15),
                      FadeIn(heads[0]), FadeIn(heads[1]), run_time=1.4)
            self.play(FadeIn(both, lag_ratio=0.15), FadeIn(heads[2]), run_time=1.4)
            self.play(FadeIn(mark), FadeIn(quote), run_time=0.8)
