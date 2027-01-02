# Changelog

## Not released

- A list of the usual threads, drills and clearance holes, metric and inch, each block with its public sources (`src/tables`; `threads()`, `drills()`, `clearances()`). A thread or a number drill that was read and is not in it has the new doubt `Doubt::Unusual`, and what one look-alike makes of it stands last among the `others`: `1/4-2O` has `1/4-20` beside it, and `M8x1.1` only the mark. The letters stay as they were read. `unusual()` asks the same of any text (#46).

## 0.1.0 (2027-01-02)

The first release. It reads clean CAD lettering well enough to help a program that looks at its marks; what is not good yet stands in the table of the README.

- The letter reader of [pdf2sc](https://github.com/mkinney/pdf2sc) is a crate of its own, with its history. It reads as it did there, byte for byte.
- It needs about 40 % less time for a sheet: the sums of the network and the distances to the kept examples are the same, in the same order, and wait less for each other.
- A small public interface: `Reader`, `Page` in, `Answer` and `Text` out. No dependency.
- `examples/read` reads a PNG and prints its texts. It opens no PDF and no JPEG, as it did in pdf2sc.
- A text that reads surely both ways round has the doubt `Turned`, with the other reading among its `others`, when the other texts of the page stand the other way. Where they do not say how it stands, a text that is found on its head, or on its side the other way, has it too. A text that reads surely both ways round, and is neither a size nor a word this way but a plain size from its other end, has it however the others stand: `96↧` and 196. A plain size is a number (`12`, `.5`, `0.25`, not `086`) with at most one of Ø, R, M, SR, SØ and CR before it and at most one of °, " and ' behind it, or several of these with X or ± between them, as with a count (`4X Ø.281`). A size written in another way, such as in brackets, with a decimal comma or as a fraction, gets no mark by its form: `(93)` on its head can come out as a sure `(E6)` (#35). A word gets none either: 77 on its head, alone or beside level texts, can still come out as a sure `LL`. A 6 that stands as drawings are read stays sure (#13).
- Limits in lower digits beside a size are texts of their own, and `Text::limit_of` says which text is their size: a 4 with a lower limit of 0 is not 40 (#2). A small ring at the head of a number is settled as its degree sign or as a limit of 0 only when exactly one of the two fits all that stands there; else each text of the group has the new doubt `Doubt::Limit`, and the other reading.
- 531 values, each a test of its own, and `examples/score` for sets that must stay private.
- A number whose point has as much room as a digit is one text: `1.6`, and no longer `1.` and `6` (#1). It always has a mark, and the two texts are its first other reading. A page on which a number was joined is read a second time by the gaps alone, as before, and each of its texts is compared: it is sure only where the old way has the same text from the same signs and is sure of it. Else it has a mark, and what the old way says beside it. Where a gap at a point can be a blank by its width, as in `1. 6` or `21 .8`, what is read has a mark too. More right numbers have a mark now.
- A text that stands aslant is read as one text: the direction of a row comes from its own signs before they are joined, so a number at 30 degrees is no longer cut at its point (#12). Such a text is never sure: it has the new doubt `Doubt::Aslant`, and what is read of its signs without rows aslant is the first of its `others`. What was sure without this stays as it is, unless three signs or more agree on a longer text with all of its signs.
- A letter of a picture is no longer sure where the picture shows the one more stroke of another letter, also where it is pale, thin, short or broken: an `E` with a weak middle bar is not a sure `C` (#38). The same holds for an `E` or a `P` as `F`, `G` as `C`, `R` as `P` (with a slanted or a steep leg, and the upright leg of slanted lettering), `8` or `B` as `3`, `8` as `9` or `0`, `7` as `1`, `I` as `L`, `Ø` as `0` and `±` as `+`. The other letter is its first candidate. Nothing is sure that was not sure before. Still missed: often a faint slash in a narrow `Ø`; in slanted lettering most of the `E` with a weak foot that were a sure `F`; now and then an `E` or a `P` as `F`, `G` as `C`, `R` as `P`, `7` as `1`, `8` as `3`, `9` or `0`, and `±` as `+`; and a `Z` with a pale stroke can be lost from its word. `tests/judge/known-weak.txt` names those of our usual pages; of slanted lettering it has only the `R`.

What the reader had learned before the move (issue numbers of pdf2sc):

- One reader for strokes, filled shapes and pictures; what it is not sure of is marked (#309).
- Real lettering by hand is measured: 2,511 signs, and pairs, words and sizes, cut out of public old plates (#477).
