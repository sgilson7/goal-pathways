"""The kept cards fold into one path (P12): code scene for the path-built clip.

Three small cards, each with its steps, slide into one column of numbered
circles; a step two cards share lands once, on top of itself. No words.
"""
from manim import Circle, FadeIn, FadeOut, Line, RoundedRectangle, VGroup

from stepscene import StepScene

PX = 100
# each card's steps as (step, colour key); "b" is in two cards and lands once
CARDS = [[("a", "teal"), ("b", "amber")], [("b", "amber"), ("c", "keep")], [("d", "helper"), ("e", "teal")]]
ORDER = ["a", "b", "c", "d", "e"]
ROW_H, COL_X = 44, 30


def bar(scene, key):
    return Line([0, 0, 0], [140, 0, 0]).set_stroke(scene.ink(key), 10 * PX)


class Animation(StepScene):
    def construct(self):
        cards, steps = VGroup(), []
        for k, card in enumerate(CARDS):
            box = RoundedRectangle(width=180, height=96, corner_radius=14).set_fill(self.ink("card"), 1)
            box.set_stroke(self.ink("fg"), 3 * PX).move_to([-210, 110 - k * 110, 0])
            rows = VGroup(*[bar(self, key) for _, key in card]).arrange([0, -1, 0], buff=22).move_to(box)
            cards.add(VGroup(box, rows))
            steps += [(name, b) for (name, _), b in zip(card, rows)]
        slots = {n: [COL_X, 88 - k * ROW_H, 0] for k, n in enumerate(ORDER)}
        dots = VGroup(*[Circle(radius=14).set_fill(self.ink("amber"), 1).set_stroke(self.ink("fg"), 3 * PX)
                        .move_to([COL_X - 110, slots[n][1], 0]) for n in ORDER])
        self.add(cards)
        with self.step():
            self.play(*[b.animate.move_to([slots[n][0], slots[n][1], 0]) for n, b in steps], run_time=1.2)
            self.play(FadeOut(VGroup(*[c[0] for c in cards])), FadeIn(dots, lag_ratio=0.2), run_time=0.8)
