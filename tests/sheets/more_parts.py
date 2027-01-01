"""Six more made-up parts for the untidy test sheets (#266), as those in parts.py: a stepped shaft, a flange, a plate with a slot, a block
with a step, the lower half of a clamp, a cover. All are our own; none is a real part or a size from a standard. Original code, no packages.
"""

from grooves import Groove, Slot
from parts import PARTS, Bar, Long, Part, Rod, Round


def shaft():
    r = 1.5 / 2
    ends = 0, 0.875, 2.125, 3.25, 4.5
    steps = [Rod(0, (r, r), d, a, b) for d, a, b in zip((0.875, 1.5, 1.125, 0.75), ends, ends[1:])]
    low = [r - s.d / 2 for s in steps]
    across = lambda i, x, side, row=0: Long("front", (x, 0, low[i]), (x, 0, low[i] + steps[i].d), side, row, round=True)
    return Part("STEPPED SHAFT", "inch", "STEEL", ("front", "side"), tuple(steps), (), (
        Long("front", (0, 0, low[0]), (0.875, 0, 0), "below"), Long("front", (0.875, 0, 0), (2.125, 0, 0), "below"),
        Long("front", (2.125, 0, 0), (3.25, 0, low[2]), "below"), Long("front", (0, 0, low[0]), (4.5, 0, low[3]), "below", 1),
        across(0, 0, "left"), across(1, 0.875, "left", 1), across(3, 4.5, "right"), across(2, 3.25, "right", 1)),
                "four diameters, the largest one in the middle")


def flange():
    r = 45
    disc, hub, bore = Rod(0, (r, r), 90, 0, 12), Rod(0, (r, r), 46, 12, 34), Rod(0, (r, r), 25, 0, 34)
    circle = Rod(0, (r, r), 68, 0, 12)
    small = [Rod(0, (r + u, r + v), 9, 0, 12) for u, v in ((34, 0), (0, 34), (-34, 0), (0, -34))]
    return Part("FLANGE", "mm", "STEEL", ("front", "side"), (disc, hub), (bore, *small), (
        Long("front", (0, 0, 0), (12, 0, 0), "below"), Long("front", (0, 0, 0), (34, 0, r - 23), "below", 1),
        Long("front", (0, 0, 0), (0, 0, 90), "left", round=True), Long("front", (34, 0, r - 23), (34, 0, r + 23), "right", round=True),
        Round("side", bore, "right", through=True), Round("side", small[1], "left", count=4, through=True),
        Round("side", circle, "right", note="BC")), "a disc with a hub, a bore and four holes on a bolt circle", ("front", r), (circle,))


def slotted():
    slot, hole = Slot((62, 26), 44, 14, 10), Rod(1, (20, 26), 12, 0, 10)
    left, right = 40, 84
    return Part("SLOTTED PLATE", "mm", "ALUMINUM", ("front", "side"), (Bar(((0, 0), (98, 0), (98, 52), (0, 52)), 10),), (slot, hole), (
        Long("front", (0, 0, 0), (20, 0, 26), "below"), Long("front", (left, 0, 26), (right, 0, 26), "below"),
        Long("front", (0, 0, 0), (left, 0, 26), "below", 1), Long("front", (0, 0, 0), (98, 0, 0), "below", 2),
        Long("front", (0, 0, 0), (20, 0, 26), "left"), Long("front", (0, 0, 0), (0, 0, 52), "left", 1),
        Long("front", (62, 0, 19), (62, 0, 33), "right"), Long("side", (0, 0, 0), (0, 10, 0), "below"),
        Round("front", hole, "left", through=True)), "a plate with a slot that has round ends, and a hole", ("side", 62))


def step():
    hole = Rod(2, (2.125, 0.625), 0.406, 0, 0.75)
    return Part("STEP BLOCK", "inch", "STEEL", ("front", "side", "above"),
                (Bar(((0, 0), (2.75, 0), (2.75, 0.75), (1.5, 0.75), (1.5, 1.375), (0, 1.375)), 1.625),), (hole,), (
        Long("front", (0, 0, 0), (2.75, 0, 0), "below"), Long("front", (0, 0, 1.375), (1.5, 0, 1.375), "above"),
        Long("front", (0, 0, 0), (0, 0, 1.375), "left"), Long("front", (2.75, 0, 0), (2.75, 0, 0.75), "right"),
        Long("side", (0, 0, 0), (0, 1.625, 0), "below"),
        Long("above", (0, 0, 0), (2.125, 0.625, 0), "below"), Long("above", (2.75, 0, 0), (2.125, 0.625, 0), "right"),
        Round("above", hole, "right", through=True)), "a block with a step and a hole in its lower part", ("front", 0.625))


def clamp():
    groove = Groove((36, 24), 28, 0, 30)
    bolts = [Rod(2, (x, 15), 8.5, 0, 24) for x in (10, 62)]
    return Part("CLAMP HALF", "mm", "STEEL", ("front", "side", "above"), (Bar(((0, 0), (72, 0), (72, 24), (0, 24)), 30),), (groove, *bolts), (
        Long("front", (0, 0, 0), (72, 0, 0), "below", 1), Long("front", (0, 0, 0), (36, 0, 24), "below"),
        Long("front", (0, 0, 0), (0, 0, 24), "left"), Long("side", (0, 0, 0), (0, 30, 0), "below"),
        Long("above", (0, 0, 0), (10, 15, 0), "below"), Long("above", (10, 15, 0), (62, 15, 0), "below"),
        Long("above", (72, 0, 0), (62, 15, 0), "right"),
        Round("front", groove, "right"), Round("above", bolts[1], "right", count=2, through=True)),
                "a block with a half round groove and two holes", ("front", 15))


def cover():
    corners = [Rod(1, (x, z), 6.6, 0, 11) for z in (9, 61) for x in (9, 87)]
    pocket = Rod(1, (40, 35), 42, 0, 6)
    return Part("COVER", "mm", "ALUMINUM", ("front", "side"), (Bar(((0, 0), (96, 0), (96, 70), (0, 70)), 11),), (*corners, pocket), (
        Long("front", (0, 0, 0), (9, 0, 9), "below"), Long("front", (9, 0, 9), (87, 0, 9), "below"),
        Long("front", (0, 0, 0), (40, 0, 35), "below", 1), Long("front", (0, 0, 0), (96, 0, 0), "below", 2),
        Long("front", (96, 0, 0), (87, 0, 9), "right"), Long("front", (87, 0, 9), (87, 0, 61), "right"),
        Long("front", (0, 0, 0), (40, 0, 35), "left"), Long("front", (0, 0, 0), (0, 0, 70), "left", 1),
        Long("side", (0, 0, 0), (0, 11, 0), "below"),
        Round("front", corners[3], "right", count=4, through=True), Round("front", pocket, "left", deep=True)),
                "a plate with four holes and a round pocket that does not go through", ("side", 40))


PARTS |= {"shaft": shaft, "flange": flange, "slotted": slotted, "step": step, "clamp": clamp, "cover": cover}
