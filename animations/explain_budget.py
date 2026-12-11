"""A budget's flow (P12): code scene for explain-budget.

What comes in is one bar; it splits into needs, wants and savings, each as
wide as its share. The amounts and labels come from the scene file's params,
which tools/manim/clips.py takes from the core (crates/core/src/explain.rs).
"""
import numpy as np
from manim import FadeIn, Rectangle, VGroup

from stepscene import StepScene

PX = 100
WIDE, TALL, GAP = 520, 46, 16
KEYS = ("amber", "teal", "keep")


class Animation(StepScene):
    def construct(self):
        p = self.scene_data["params"]
        t, parts = p["texts"], p["values"][0]
        total = sum(parts)
        whole = Rectangle(width=WIDE, height=TALL).set_fill(self.ink("card"), 1).set_stroke(self.ink("fg"), 3 * PX)
        whole.move_to([0, 80, 0])
        came = self.words(t["in"], px=20, weight="bold").next_to(whole, [0, 1, 0], buff=14)
        note = self.words(t["note"], px=14, colour="muted").move_to([0, -150, 0])
        pieces, left = [], -WIDE / 2
        for k, c in enumerate(parts):
            w = WIDE * c / total
            r = Rectangle(width=w, height=TALL).set_fill(self.ink(KEYS[k]), 1).set_stroke(self.ink("fg"), 3 * PX)
            pieces.append(r.move_to([left + w / 2, 80, 0]))
            left += w
        span = WIDE + GAP * (len(parts) - 1)
        x, labels, goes = -span / 2, VGroup(), []
        for k, r in enumerate(pieces):
            w = r.width
            goes.append(r.animate.move_to([x + w / 2, -20, 0]))
            head, _, amount = t[f"part_{k}"].partition(": ")
            lab = VGroup(self.words(head + ":", px=15, weight="bold"), self.words(amount, px=15))
            labels.add(lab.arrange([0, -1, 0], buff=4).move_to([x + w / 2, -80, 0]))
            x += w + GAP
        self.add(came, whole)
        with self.step():
            self.play(FadeIn(VGroup(*pieces)), run_time=0.6)
            self.play(*goes, run_time=1.4)
            self.play(FadeIn(labels, lag_ratio=0.3), FadeIn(note), run_time=1.2)
