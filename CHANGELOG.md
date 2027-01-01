# Changelog

## Not released

- The letter reader of [pdf2sc](https://github.com/mkinney/pdf2sc) is a crate of its own, with its history. It reads as it did there, byte for byte.
- It needs about 40 % less time for a sheet: the sums of the network and the distances to the kept examples are the same, in the same order, and wait less for each other.
- A small public interface: `Reader`, `Page` in, `Answer` and `Text` out. No dependency.
- `examples/read` reads a PNG and prints its texts. It opens no PDF and no JPEG, as it did in pdf2sc.
- A text that reads surely both ways round has the doubt `Turned`, with the other reading among its `others`, when the other texts of the page stand the other way. Where they do not say how it stands, a text that is found on its head, or on its side the other way, has it too. A text that is a size only from its other end has it however the others stand: `96↧` and 196. A 6 that stands as drawings are read stays sure (#13).
- 352 values, each a test of its own, and `examples/score` for sets that must stay private.

What the reader had learned before the move (issue numbers of pdf2sc):

- One reader for strokes, filled shapes and pictures; what it is not sure of is marked (#309).
- Real lettering by hand is measured: 2,511 signs, and pairs, words and sizes, cut out of public old plates (#477).
