"""Compound interest (P12): code scene for explain-compound.

One bar a year for twenty years: the plain part is interest on the start
alone, the amber part on top is interest earned on earlier interest, and it
grows faster each year. Values and labels come from the scene file's params,
which tools/manim/clips.py takes from the core (crates/core/src/explain.rs).
"""
import numpy as np
from manim import FadeIn, GrowFromEdge, Line, Rectangle, VGroup, DOWN

from stepscene import StepScene

PX = 100
LEFT, BASE, TALL, BAR, GAP = -290, -110, 200, 11, 5
WRAP = 24


def wrap(text, width):
    lines, line = [], ""
    for word in text.split():
        if line and len(line) + 1 + len(word) > width:
            lines.append(line)
            line = word
        else:
            line = f"{line} {word}".strip()
    return lines + [line]


class Animation(StepScene):
    def block(self, text, px, weight="normal", colour="fg"):
        g = VGroup(*[self.words(x, px=px, weight=weight, colour=colour) for x in wrap(text, WRAP)])
        return g.arrange([0, -1, 0], buff=4, aligned_edge=np.array([-1, 0, 0]))

    def construct(self):
        p = self.scene_data["params"]
        t = p["texts"]
        both, plain = p["values"]
        high = both[-1]

        def h(c):
            return TALL * c / high
        bars = []
        for y, (b, s) in enumerate(zip(both, plain)):
            x = LEFT + y * (BAR + GAP)
            low = Rectangle(width=BAR, height=h(s)).set_fill(self.ink("teal"), 1).set_stroke(width=0)
            low.move_to([x, BASE + h(s) / 2, 0])
            parts = [low]
            if b > s:
                top = Rectangle(width=BAR, height=h(b) - h(s)).set_fill(self.ink("helper"), 1).set_stroke(width=0)
                top.move_to([x, BASE + h(s) + (h(b) - h(s)) / 2, 0])
                parts.append(top)
            bars.append(VGroup(*parts))
        floor = Line([LEFT - 10, BASE, 0], [LEFT + len(both) * (BAR + GAP), BASE, 0]).set_stroke(self.ink("line"), 2 * PX)
        title = self.words(t["start"], px=18, weight="bold").move_to([0, 148, 0])
        note = self.words(t["note"], px=14, colour="muted").move_to([0, -150, 0])
        rows = []
        for key, colour in (("end_both", None), ("end_plain", "teal"), ("extra", "helper")):
            words = self.block(t[key], 15, "bold" if colour is None else "normal")
            if colour:
                sw = Rectangle(width=14, height=14).set_fill(self.ink(colour), 1).set_stroke(width=0)
                rows.append(VGroup(sw, words).arrange([1, 0, 0], buff=10, aligned_edge=np.array([0, 1, 0])))
            else:
                rows.append(words)
        legend = VGroup(*rows).arrange([0, -1, 0], buff=18, aligned_edge=np.array([-1, 0, 0])).move_to([175, 10, 0])
        self.add(title, floor)
        with self.step():
            for k, bar in enumerate(bars):
                self.play(*[GrowFromEdge(part, DOWN) for part in bar], run_time=0.16)
            self.play(FadeIn(legend, lag_ratio=0.3), FadeIn(note), run_time=1.2)
