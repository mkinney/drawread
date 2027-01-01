# Changelog

## Not released

- The letter reader of [pdf2sc](https://github.com/mkinney/pdf2sc) is a crate of its own, with its history. It reads as it did there, byte for byte.
- It needs about 40 % less time for a sheet: the sums of the network and the distances to the kept examples are the same, in the same order, and wait less for each other.
- A small public interface: `Reader`, `Page` in, `Answer` and `Text` out. No dependency.
- `examples/read` reads a PNG and prints its texts. It opens no PDF and no JPEG, as it did in pdf2sc.
- Limits in lower digits beside a size are texts of their own, and `Text::limit_of` says which text is their size: a 4 with a lower limit of 0 is not 40 (#2). A small ring at the head of a number is settled as its degree sign or as a limit of 0 only when exactly one of the two fits all that stands there; else each text of the group has the new doubt `Doubt::Limit`, and the other reading.
- 438 values, each a test of its own, and `examples/score` for sets that must stay private.
- A text that stands aslant is read as a level one: the direction of a row comes from its own signs before they are joined, so a number at 30 degrees is no longer cut at its point (#12). Where a sign can belong to a row aslant or to the row beside it, the texts have the new doubt `Doubt::Aslant`.

What the reader had learned before the move (issue numbers of pdf2sc):

- One reader for strokes, filled shapes and pictures; what it is not sure of is marked (#309).
- Real lettering by hand is measured: 2,511 signs, and pairs, words and sizes, cut out of public old plates (#477).
