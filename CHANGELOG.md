# Changelog

## Not released

- The letter reader of [pdf2sc](https://github.com/mkinney/pdf2sc) is a crate of its own, with its history. It reads as it did there, byte for byte.
- It needs about 40 % less time for a sheet: the sums of the network and the distances to the kept examples are the same, in the same order, and wait less for each other.
- A small public interface: `Reader`, `Page` in, `Answer` and `Text` out. No dependency.
- `examples/read` reads a PNG and prints its texts. It opens no PDF and no JPEG, as it did in pdf2sc.
- A text that reads surely both ways round has the doubt `Turned`, with the other reading among its `others`, when the other texts of the page stand the other way. Where they do not say how it stands, a text that is found on its head, or on its side the other way, has it too. A text that is a size only from its other end, and neither a size nor a word this way, has it however the others stand: `96↧` and 196. So 77 on its head, alone or beside level texts, can still come out as a sure `LL`. A 6 that stands as drawings are read stays sure (#13).
- Limits in lower digits beside a size are texts of their own, and `Text::limit_of` says which text is their size: a 4 with a lower limit of 0 is not 40 (#2). A small ring at the head of a number is settled as its degree sign or as a limit of 0 only when exactly one of the two fits all that stands there; else each text of the group has the new doubt `Doubt::Limit`, and the other reading.
- 430 values, each a test of its own, and `examples/score` for sets that must stay private.

What the reader had learned before the move (issue numbers of pdf2sc):

- One reader for strokes, filled shapes and pictures; what it is not sure of is marked (#309).
- Real lettering by hand is measured: 2,511 signs, and pairs, words and sizes, cut out of public old plates (#477).
