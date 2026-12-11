"""A source opens at the quoted passage (P12): code scene for source-open.

The chat's reply on the left points at the saved copy of its source on the
right; the passage it quoted lights up there, as the page's viewer marks it.
No words: lines stand for text.
"""
import numpy as np
from manim import Arrow, Create, FadeIn, Line, Rectangle, RoundedRectangle, VGroup

from stepscene import StepScene

PX = 100
LINES, MARKED = 9, (4, 5)


class Animation(StepScene):
    def construct(self):
        bubble = RoundedRectangle(width=200, height=100, corner_radius=18).set_fill(self.ink("card"), 1)
        bubble.set_stroke(self.ink("fg"), 3 * PX).move_to([-180, 40, 0])
        said = VGroup(*[Line([0, 0, 0], [w, 0, 0]).set_stroke(self.ink("line"), 8 * PX) for w in (150, 120, 90)])
        said.arrange([0, -1, 0], buff=16, aligned_edge=np.array([-1, 0, 0])).move_to(bubble)
        page = Rectangle(width=220, height=280).set_fill(self.ink("card"), 1).set_stroke(self.ink("fg"), 3 * PX)
        page.move_to([150, 0, 0])
        text = VGroup(*[Line([0, 0, 0], [170 - (k % 3) * 22, 0, 0]).set_stroke(self.ink("line"), 7 * PX)
                        for k in range(LINES)])
        text.arrange([0, -1, 0], buff=19, aligned_edge=np.array([-1, 0, 0])).move_to(page)
        lit = VGroup(*[text[k] for k in MARKED])
        mark = Rectangle(width=190, height=lit.height + 22).set_fill(self.ink("helper"), 1).set_stroke(width=0)
        mark.move_to(lit).set_z_index(1)
        lit.set_z_index(2)
        point = Arrow(bubble.get_right(), [page.get_left()[0], lit.get_center()[1], 0], buff=10)
        point.set_stroke(self.ink("teal"), 4 * PX).set_fill(self.ink("teal"), 1)
        self.add(bubble, said)
        with self.step():
            self.play(FadeIn(page, text, shift=np.array([0, -20, 0])), run_time=0.6)
            self.play(Create(point), run_time=0.5)
            self.play(FadeIn(mark), lit.animate.set_stroke(self.ink("fg")), run_time=0.6)
