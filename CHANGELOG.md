# Changelog

## Not released

- The letter reader of [pdf2sc](https://github.com/mkinney/pdf2sc) is a crate of its own, with its history. It reads as it did there, byte for byte.
- It needs about 40 % less time for a sheet: the sums of the network and the distances to the kept examples are the same, in the same order, and wait less for each other.
- A small public interface: `Reader`, `Page` in, `Answer` and `Text` out. No dependency.
- `examples/read` reads a PNG and prints its texts. It opens no PDF and no JPEG, as it did in pdf2sc.
- A text that reads surely both ways round has the doubt `Turned`, with the other reading among its `others`, when the other texts of the page stand the other way. Where they do not say how it stands, a text that is found on its head, or on its side the other way, has it too. A text that reads surely both ways round, and is neither a size nor a word this way but a plain size from its other end, has it however the others stand: `96↧` and 196. A plain size is a number (`12`, `.5`, `0.25`, not `086`) with at most one of Ø, R, M, SR, SØ and CR before it and at most one of °, " and ' behind it, or several of these with X or ± between them, as with a count (`4X Ø.281`). A size written in another way, such as in brackets, with a decimal comma or as a fraction, gets no mark by its form: `(93)` on its head can come out as a sure `(E6)` (#35). A word gets none either: 77 on its head, alone or beside level texts, can still come out as a sure `LL`. A 6 that stands as drawings are read stays sure (#13).
- Limits in lower digits beside a size are texts of their own, and `Text::limit_of` says which text is their size: a 4 with a lower limit of 0 is not 40 (#2). A small ring at the head of a number is settled as its degree sign or as a limit of 0 only when exactly one of the two fits all that stands there; else each text of the group has the new doubt `Doubt::Limit`, and the other reading.
- 448 values, each a test of its own, and `examples/score` for sets that must stay private.
- A text that stands aslant is read as one text: the direction of a row comes from its own signs before they are joined, so a number at 30 degrees is no longer cut at its point (#12). What was sure without this stays sure, unless three signs or more agree on a longer text; that one has the new doubt `Doubt::Aslant` and the sure one among its `others`. A new text of two signs, or of signs of unlike height, always has the doubt.

What the reader had learned before the move (issue numbers of pdf2sc):

- One reader for strokes, filled shapes and pictures; what it is not sure of is marked (#309).
- Real lettering by hand is measured: 2,511 signs, and pairs, words and sizes, cut out of public old plates (#477).
