"""Fees over time (P12): code scene for explain-fees.

The SEC's example (sources/inv-fees.txt): one start grows for twenty years
under three yearly fees, and the lines spread apart. Every value plotted and
every label comes from the scene file's params, which tools/manim/clips.py
takes from the core (crates/core/src/explain.rs); this file only places them.
"""
import numpy as np
from manim import Create, Dot, FadeIn, Line, VGroup, VMobject

from stepscene import StepScene

PX = 100
LEFT, RIGHT, BOTTOM, TOP = -280, 60, -110, 100
KEYS = ("teal", "helper", "bad")


class Animation(StepScene):
    def construct(self):
        p = self.scene_data["params"]
        t, series = p["texts"], p["values"]
        low = series[0][0]
        high = max(max(s) for s in series)
        years = len(series[0]) - 1

        def at(year, cents):
            return np.array([LEFT + (RIGHT - LEFT) * year / years,
                             BOTTOM + (TOP - BOTTOM) * (cents - low) / (high - low), 0])
        title = self.words(t["start"], px=18, weight="bold").move_to([0, 148, 0])
        note = self.words(t["note"], px=14, colour="muted").move_to([0, -150, 0])
        axes = VGroup(Line(at(0, low), at(years, low)), Line(at(0, low), at(0, high)))
        axes.set_stroke(self.ink("line"), 2 * PX)
        lines, ends, legend = VGroup(), VGroup(), VGroup()
        for k, s in enumerate(series):
            line = VMobject().set_points_as_corners([at(y, c) for y, c in enumerate(s)])
            line.set_stroke(self.ink(KEYS[k]), 4 * PX)
            lines.add(line)
            ends.add(Dot(at(years, s[-1]), radius=6, color=self.ink(KEYS[k])))
            swatch = Line([0, 0, 0], [22, 0, 0]).set_stroke(self.ink(KEYS[k]), 6 * PX)
            words = VGroup(self.words(t[f"end_{k}"], px=17, weight="bold"),
                           self.words(t[f"fee_{k}"], px=14, colour="muted"))
            words.arrange([0, -1, 0], buff=4, aligned_edge=np.array([-1, 0, 0]))
            legend.add(VGroup(swatch, words).arrange([1, 0, 0], buff=10))
        legend.arrange([0, -1, 0], buff=16, aligned_edge=np.array([-1, 0, 0])).move_to([195, 0, 0])
        self.add(title, axes)
        with self.step():
            self.play(*[Create(line) for line in lines], run_time=3.0)
            self.play(FadeIn(ends), FadeIn(legend, lag_ratio=0.3), FadeIn(note), run_time=1.2)
