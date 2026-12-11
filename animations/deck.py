"""A new deck opens (P12): code scene for every deck-* clip.

The decks' names sit in a row of tabs, as on the page; the underline slides
from the deck before to the new one, and an empty card rises under it. The
names and which one is new come from the scene file's params (intake.json).
"""
from manim import FadeIn, Line, RoundedRectangle, VGroup

from stepscene import StepScene

PX = 100
TABS_Y, GAP = 120, 30


class Animation(StepScene):
    def construct(self):
        p = self.scene_data["params"]
        at = p["at"]
        tabs = VGroup(*[self.words(t, px=17, weight="bold" if k == at else "normal",
                                   colour="fg" if k == at else "muted") for k, t in enumerate(p["tabs"])])
        tabs.arrange([1, 0, 0], buff=GAP).move_to([0, TABS_Y, 0])
        rule = Line([-300, TABS_Y - 20, 0], [300, TABS_Y - 20, 0]).set_stroke(self.ink("line"), 2 * PX)

        def under(k):
            t = tabs[k]
            return Line([t.get_left()[0], TABS_Y - 20, 0], [t.get_right()[0], TABS_Y - 20, 0]).set_stroke(
                self.ink("fg"), 5 * PX)
        mark = under(max(at - 1, 0))
        card = RoundedRectangle(width=280, height=170, corner_radius=20).set_fill(self.ink("card"), 1)
        card.set_stroke(self.ink("fg"), 3 * PX).move_to([0, -200, 0])
        self.add(rule, tabs, mark)
        with self.step():
            self.play(mark.animate.become(under(at)), run_time=0.6)
            self.play(FadeIn(card), card.animate.move_to([0, -30, 0]), run_time=0.7)
