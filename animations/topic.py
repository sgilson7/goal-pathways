"""The path rebuilds around a topic (P12): code scene for every topic-* clip.

The topic's name, from the scene file's params (topics.json), drops in as a
tag; the old steps slide away and the topic's own steps rise in under it.
"""
import numpy as np
from manim import FadeIn, FadeOut, Line, RoundedRectangle, VGroup

from stepscene import StepScene

PX = 100
ROW_H = 48


def rows(scene, key, widths):
    out = VGroup()
    for w in widths:
        box = RoundedRectangle(width=300, height=36, corner_radius=10).set_fill(scene.ink("card"), 1)
        box.set_stroke(scene.ink("fg"), 2 * PX)
        out.add(VGroup(box, Line([-130, 0, 0], [-130 + w, 0, 0]).set_stroke(scene.ink(key), 8 * PX)))
    return out.arrange([0, -1, 0], buff=ROW_H - 36)


class Animation(StepScene):
    def construct(self):
        p = self.scene_data["params"]
        name = self.words(p["topic"], px=22, weight="bold")
        deck = self.words(p["deck"], px=14, colour="muted")
        tag_box = RoundedRectangle(width=max(name.width, deck.width) + 48, height=70, corner_radius=20)
        tag_box.set_fill(self.ink("amber"), 1).set_stroke(self.ink("fg"), 3 * PX)
        words = VGroup(deck, name).arrange([0, -1, 0], buff=6)
        tag = VGroup(tag_box, words.move_to(tag_box)).move_to([0, 115, 0])
        old = rows(self, "line", (200, 160, 220)).move_to([0, -50, 0])
        new = rows(self, "teal", (220, 180, 240)).move_to([0, -50, 0])
        self.add(old)
        with self.step():
            self.play(FadeIn(tag, shift=np.array([0, -30, 0])), FadeOut(old, shift=np.array([-80, 0, 0])), run_time=0.8)
            self.play(FadeIn(new, shift=np.array([0, -40, 0]), lag_ratio=0.25), run_time=1.0)
