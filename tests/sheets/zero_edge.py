"""Sizes from one zero edge on a view of a made-up part (#370): in place of dimension lines with arrows, each place has a thin line that ends
at a number, and the number says how far it is from the place with the 0. Original code, no packages.
"""

from paper import CAP


def spread(places, room):
    """Where the numbers stand, in the order of the places and at least so far apart, each as near to its place as it can."""
    groups = []
    for at in places:
        groups.append([[at], at])
        while len(groups) > 1 and groups[-1][1] - groups[-2][1] < room * (len(groups[-1][0]) + len(groups[-2][0])) / 2:
            last = groups.pop()[0]
            groups[-1][0] += last
            groups[-1][1] = sum(groups[-1][0]) / len(groups[-1][0])
    return [middle + room * (i - (len(some) - 1) / 2) for some, middle in groups for i in range(len(some))]


def row(view, side, asked, number):
    """All sizes of one side of a view as one row. `number`: how the sheet writes a value. Gives how far it reaches from the view."""
    s, look, box = view.s, view.look, view.box()
    level = side in ("below", "above")  # the places are counted from left to right, and the numbers stand upright
    i, way = 0 if level else 1, 1 if side in ("above", "right") else -1
    edge = {"below": box[1], "above": box[3], "left": box[0], "right": box[2]}[side]
    turned = lambda u, v: (u, v) if level else (v, u)
    found = {}
    for one in asked:
        for p in (view.flat(one.a), view.flat(one.b)):
            at = round(p[i], 3)
            if at not in found or abs(p[1 - i] - edge) < abs(found[at][1 - i] - edge):
                found[at] = p
    places = sorted(found)
    zero = places[0 if look["zero_edge"] == "low" else -1]
    end, size, far = edge + way * look["first"], look["size"], 0
    for at, to in zip(places, spread(places, 1.5 * size)):
        u, v = view.start(found[at], side, way, level)
        points = [(u, v), (u, end)]
        if abs(to - at) > 0.3:  # no room for the number: its line steps aside
            points = [(u, v), (u, end - way * 0.62 * look["first"]), (to, end - way * 0.3 * look["first"]), (to, end)]
        for a, b in zip(points, points[1:]):
            s.line(*turned(*a), *turned(*b), look["thin"])
        value = round(abs(at - zero) / view.k, 3)
        words = "0" if at == zero else number(value)
        long = s.wide(words)
        begin, beside = end + way * 3 - (long if way < 0 else 0), points[-1][0]
        x, y = (beside + CAP / 2 * size, begin) if level else (begin, beside - CAP / 2 * size)
        turn = 90 if level else 0
        put, far = s.put(x, y, words, turn=turn), max(far, long)
        if at == zero:
            s.is_other("zero", put, words)
            continue
        ends = [s.shown(*found[p]) for p in (zero, at)]
        s.is_size(words, value, "length", put, {"points": ends}, [turned(zero, end), turned(at, end)], turn=turn)
    return look["first"] + 3 + far
