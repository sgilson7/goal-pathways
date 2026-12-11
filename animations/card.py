"""A pathway card arrives on the deck (P12): code scene for every card-* clip.

The card's title and deck come from the scene file's params, which
tools/manim/clips.py takes from pathways.json and intake.json; this file
holds no words. The card rises into place, tilted, and settles, the way the
page's card sits under its deck's tabs.
"""
import numpy as np
from manim import DEGREES, FadeIn, RoundedRectangle, VGroup, rate_functions

from stepscene import StepScene

CARD_W, CARD_H, CARD_R = 320, 190, 20
PX = 100           # Manim stroke_width per scene pixel (render.py)
WRAP = 22          # characters per line of the title
START_Y, TILT = -300, 8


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
    def construct(self):
        p = self.scene_data["params"]
        card = RoundedRectangle(width=CARD_W, height=CARD_H, corner_radius=CARD_R)
        card.set_fill(self.ink("card"), 1).set_stroke(self.ink("fg"), 3 * PX)
        pill_text = self.words(p["deck"], px=14, weight="semibold")
        pill = RoundedRectangle(width=pill_text.width + 28, height=30, corner_radius=15)
        pill.set_fill(self.ink("amber"), 1).set_stroke(self.ink("fg"), 2 * PX)
        pill_text.move_to(pill)
        tag = VGroup(pill, pill_text).move_to([0, CARD_H / 2 - 34, 0])
        title = VGroup(*[self.words(t, px=24, weight="bold") for t in wrap(p["title"], WRAP)])
        title.arrange(np.array([0, -1, 0]), buff=8).move_to([0, -14, 0])
        whole = VGroup(card, tag, title)
        whole.rotate(-TILT * DEGREES).shift([0, START_Y, 0])
        with self.step():
            self.play(FadeIn(whole, run_time=0.4))
            self.play(whole.animate.shift([0, -START_Y, 0]).rotate(TILT * DEGREES),
                      run_time=0.8, rate_func=rate_functions.ease_out_back)
