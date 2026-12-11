"""A card leaves the deck (P12): code scene for the kept and skipped clips.

Kept: the card swings right into the path, a short stack at the right edge,
and a tick marks it. Skipped: it swings left and fades out of the deck. The
scene file's params say which way; there are no words in the picture.
"""
from manim import DEGREES, Circle, FadeIn, FadeOut, Line, RoundedRectangle, VGroup

from stepscene import StepScene

PX = 100
CARD_W, CARD_H = 220, 140
PATH_X, ROW_H = 140, 44


def card(scene, w, h, r):
    c = RoundedRectangle(width=w, height=h, corner_radius=r)
    return c.set_fill(scene.ink("card"), 1).set_stroke(scene.ink("fg"), 3 * PX)


def bars(scene, w, n, gap):
    rows = VGroup(*[Line([-w / 2, 0, 0], [w / 2 - k * 18, 0, 0]) for k in range(n)])
    for b in rows:
        b.set_stroke(scene.ink("line"), 8 * PX)
    return rows.arrange([0, -1, 0], buff=gap)


class Animation(StepScene):
    def construct(self):
        right = self.scene_data["params"]["way"] == "right"
        whole = VGroup(card(self, CARD_W, CARD_H, 18), bars(self, 140, 3, 18))
        self.add(whole)
        if right:
            path = VGroup(*[card(self, 150, 34, 10).move_to([PATH_X, -60 + k * ROW_H, 0]) for k in range(2)])
            slot = [PATH_X, -60 + 2 * ROW_H, 0]
            ring = Circle(radius=22).set_fill(self.ink("keep"), 1).set_stroke(self.ink("fg"), 3 * PX)
            tick = VGroup(Line([-9, 0, 0], [-2, -8, 0]), Line([-2, -8, 0], [11, 9, 0]))
            tick.set_stroke(self.ink("fg"), 4 * PX)
            mark = VGroup(ring, tick).move_to([PATH_X + 100, slot[1], 0])
            with self.step():
                self.play(FadeIn(path), whole.animate.rotate(-10 * DEGREES).shift([60, 10, 0]), run_time=0.3)
                self.play(whole[0].animate.rotate(10 * DEGREES).stretch_to_fit_width(150).stretch_to_fit_height(34)
                          .move_to(slot), FadeOut(whole[1]), run_time=0.4)
                self.play(FadeIn(mark, scale=0.5), run_time=0.2)
        else:
            with self.step():
                self.play(whole.animate.rotate(12 * DEGREES).shift([-200, -30, 0]).set_opacity(0.2), run_time=0.8)
