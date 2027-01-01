"""How a sheet from the time of ink and tracing cloth says a size, for the made-up sheets that look old (#266): fractions of an inch, inch marks,
DIA., DRILL and REAM in words, R behind the number, a hole with its notes in rows; and what its title block says. Usual words of the
trade, written as anybody sees them on the published sheets in tests/public. Names and numbers are made up. Original code, no packages.
"""

from styles import Luck

SMALL = {"mm": 25, "inch": 1}  # up to here a hole is drilled or reamed, above it is bored
LATER = ["TAP AT ASSEMBLY", "REAM AT ASSEMBLY"]  # no thread and no other size: the hole stays as large as it says


def number(value, unit, look, luck):
    """2 3/4", .406, 0'-4 1/2" or 16: a number of 64ths as a fraction, where the sheet has fractions."""
    if unit == "mm":
        return f"{value:g}"
    parts, whole = value * 64, int(value)
    mark = look["marks"] and luck.chance.random() < 0.85
    if look["fractions"] and abs(parts - round(parts)) < 1e-9:
        top, low = round(parts) - 64 * whole, 64
        while top and top % 2 == 0:
            top, low = top // 2, low // 2
        words = " ".join([*([str(whole)] if whole or not top else []), *([f"{top}/{low}"] if top else [])])
        if mark and look["marks"] == "feet" and value >= 2:
            return f"0'-{words}\""
    else:
        words = f"{value:.3f}".removeprefix("0") if look["zeros"] else f"{value:.3f}".rstrip("0").rstrip(".").removeprefix("0")
    return words + ('"' if mark else "")


def long(value, is_round, unit, look, luck):
    return number(value, unit, look, luck) + (luck.pick([" DIA.", " DIA.", " D."]) if is_round else "")


def hole(one, unit, look, luck, half):
    """What stands at a leader: for each size its rows, its value, its kind, its round, and for how many it counts."""
    said, rod = lambda value: number(value, unit, look, luck), one.rod
    if half:
        return [([luck.pick([f"{said(rod.d / 2)} R", f"{said(rod.d / 2)} RAD."])], rod.d / 2, "radius", rod, one.count)]
    if one.through:
        small = rod.d <= SMALL[unit]
        rows = [f"{said(rod.d)} {luck.pick(['DRILL', 'DRILL', 'REAM'] if small else ['BORE', 'BORE', 'DIA.'])}"]
        rows[0] += luck.pick(["", "", " THRU"])
        if one.count > 1:
            rows.append(f"{one.count} {luck.pick(['HOLES', 'HOLES', 'PLACES'])}")
        elif " DRILL" in rows[0] and not one.wide and luck.chance.random() < 0.3:
            rows.append(luck.pick(LATER))
    else:
        rows = [f"{said(rod.d)} DIA.{' B.C.' if one.note == 'BC' else ''}"]
    out = [(rows, rod.d, "diameter", rod, one.count)]
    if one.deep:
        out.append(([f"{said(rod.b - rod.a)} DEEP"], rod.b - rod.a, "depth", rod, 1))
    if one.wide:
        out.append(([f"C'BORE {said(one.wide.d)} DIA."], one.wide.d, "diameter", one.wide, 1))
        out.append(([f"{said(one.wide.b - one.wide.a)} DEEP"], one.wide.b - one.wide.a, "depth", one.wide, 1))
    return out


SCALES = {"4:1": "4 TIMES SIZE", "5:1": "5 TIMES SIZE", "2:1": "TWICE SIZE", "1:1": "FULL SIZE", "1:2": "HALF SIZE", "1:4": "QUARTER SIZE"}
INITIALS = ["J.D.", "A.B.", "R.K.", "W.M.", "E.S.", "T.H."]


def fields(part, look, scale, luck):
    """What the title block says, in the order of title.py."""
    out = [("NAME", part.title), ("DWG. NO.", f"{luck.pick('ABCDK')}-{int(luck.between(100, 4999))}"), ("SCALE", luck.pick([scale, SCALES[scale], SCALES[scale]])),
           ("MATERIAL", part.material), ("DIMENSIONS", {"mm": "IN MILLIMETERS", "inch": "IN INCHES"}[part.unit])]
    if look["tolerance"]:
        out.append(("LIMITS", {"mm": "\u00b10.2", "inch": luck.pick(["\u00b1.010", "\u00b1.005"])}[part.unit]))
    out.append(("PROJECTION", f"{look['angle'].upper()} ANGLE"))
    return out + [("DRAWN", "BY A SCRIPT"), ("CHECKED", luck.pick(INITIALS)), ("DATE", date(luck, year(look)))]


def year(look):
    return int(Luck(f"{look['sheet']}/year").between(12, 64.9))


def date(luck, of):
    return f"{int(luck.between(1, 12.9))}-{int(luck.between(1, 28.9))}-{of}"


NOTES = ["BREAK SHARP EDGES", "REMOVE ALL BURRS", "FINISH ALL OVER", "MAKE FROM BAR STOCK", "ONE REQUIRED", "DO NOT SCALE THIS PRINT"]


def was(changes, look, luck):
    """The rows that say what was changed, a year or two after the sheet was drawn: (letter, the new number, the old one)."""
    return [f"{letter} {new} WAS {old}  {luck.pick(INITIALS)}  {date(luck, year(look) + 1 + 2 * i)}" for i, (letter, new, old) in enumerate(changes)]
