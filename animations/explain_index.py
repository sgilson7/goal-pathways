"""What an index fund holds (P12): code scene for explain-index.

A market index is drawn as a block of companies; a slice comes off each one
and the slices stack into the fund, so the fund holds a little of all of
them. The three labels come from the scene file's params (clips.json).
"""
import numpy as np
from manim import FadeIn, Rectangle, RoundedRectangle, VGroup

from stepscene import StepScene

PX = 100
COLS, ROWS, SIDE, GAP = 4, 3, 46, 10
KEYS = ("teal", "amber", "keep", "helper", "bad", "muted")


class Animation(StepScene):
    def construct(self):
        t = self.scene_data["params"]["texts"]
        boxes, slices = VGroup(), []
        for k in range(COLS * ROWS):
            x = -250 + (k % COLS) * (SIDE + GAP)
            y = 60 - (k // COLS) * (SIDE + GAP)
            key = KEYS[k % len(KEYS)]
            boxes.add(Rectangle(width=SIDE, height=SIDE).set_fill(self.ink(key), 1)
                      .set_stroke(self.ink("fg"), 2 * PX).move_to([x, y, 0]))
            slices.append(Rectangle(width=SIDE, height=8).set_fill(self.ink(key), 1)
                          .set_stroke(self.ink("fg"), 1 * PX).move_to([x, y + SIDE / 2 - 4, 0]))
        index = self.words(t["index"], px=18, weight="bold").next_to(boxes, [0, 1, 0], buff=16)
        fund = RoundedRectangle(width=120, height=150, corner_radius=14).set_fill(self.ink("card"), 1)
        fund.set_stroke(self.ink("fg"), 3 * PX).move_to([170, 0, 0])
        fund_words = self.words(t["fund"], px=18, weight="bold").next_to(fund, [0, 1, 0], buff=16)
        each = self.words(t["each"], px=15, colour="muted").next_to(fund, [0, -1, 0], buff=14)
        bottom = fund.get_bottom()[1] + 12
        self.add(boxes, index, fund, fund_words)
        with self.step():
            self.play(FadeIn(VGroup(*slices)), run_time=0.4)
            self.play(*[s.animate.stretch_to_fit_width(96).move_to([170, bottom + 10 * k + 4, 0])
                        for k, s in enumerate(slices)], run_time=1.8)
            self.play(FadeIn(each), run_time=0.6)
