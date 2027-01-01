# The typefaces that the reader was taught with

Ten real typefaces, each unchanged as its makers gave it out, with its licence text beside it in [fonts](fonts). All ten are under the **SIL Open Font License 1.1**, which lets anyone copy them, pass them on with other work and embed them in a document. The PDFs that the charts write hold only the letters they need, and are not kept in the repository.

Sources in `google/fonts` are at its commit `d50d12f1`.

| Name | Kind | Version | Source | Licence, copyright |
|---|---|---|---|---|
| Old Standard | serif | 3.000 | [ofl/oldstandardtt](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/oldstandardtt) | [OFL 1.1](fonts/OldStandard.OFL.txt), 2011 The Old Standard Project Authors |
| Arimo | sans, as wide as Arial | 1.341 | [ofl/arimo](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/arimo) | [OFL 1.1](fonts/Arimo.OFL.txt), 2026 The Arimo Project Authors |
| Questrial | round sans, near to the letters of new CAD programs | 2.000 | [ofl/questrial](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/questrial) | [OFL 1.1](fonts/Questrial.OFL.txt), 2011 The Questrial Project Authors |
| Pathway Gothic One | narrow sans | 1.003 | [ofl/pathwaygothicone](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/pathwaygothicone) | [OFL 1.1](fonts/PathwayGothicOne.OFL.txt), 2013 The Pathway Gothic Project Authors |
| Cousine | monospace | 1.241 | [ofl/cousine](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/cousine) | [OFL 1.1](fonts/Cousine.OFL.txt), 2026 The Cousine Project Authors |
| Courier Prime | typewriter | 3.018 | [ofl/courierprime](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/courierprime) | [OFL 1.1](fonts/CourierPrime.OFL.txt), 2015 The Courier Prime Project Authors |
| Stardos Stencil | stencil | 1.001 | [ofl/stardosstencil](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/stardosstencil) | [OFL 1.1](fonts/StardosStencil.OFL.txt), 2011 Vernon Adams |
| Routed Gothic | CAD lettering: drawing templates and engraved plates | 001.000 | [dse/routed-gothic](https://github.com/dse/routed-gothic/tree/365e340d64c55cb7c57940744773e6c833e3efd9) | [OFL 1.1](fonts/RoutedGothic.OFL.txt), 2017 Darren Embry |
| Architects Daughter | neat lettering by hand | 1.003 | [ofl/architectsdaughter](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/architectsdaughter) | [OFL 1.1](fonts/ArchitectsDaughter.OFL.txt), 2010 Kimberly Geswein |
| Reenie Beanie | fast writing by hand | 1.000 | [ofl/reeniebeanie](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/reeniebeanie) | [OFL 1.1](fonts/ReenieBeanie.OFL.txt), 2010 James Grieshaber |

- **Arimo** has a changeable weight; the charts use its normal one.
- **Signs that a typeface does not have** (the frame signs, depth, counterbore, countersink, and others) come from the signs of our own in [alphabet.py](alphabet.py), as a second font in the PDF. So a fault at such a sign says nothing about the typeface. The digits, the capitals, Ø, ±, ° and × are always its own.
- **A CAD font of single open strokes** is no TrueType font, and none is here. The letters of [alphabet.py](alphabet.py) stand for that case and are named `strokes, ...`.

## Not taken

- **Liberation Sans Narrow** is under the GPL 2 with an exception, and AGENTS.md allows no GPL here.
- **Liberation Serif, Sans and Mono** are the same designs as Tinos, Arimo and Cousine: their copyright line names those three. **DejaVu** has a clear licence too, and would add no kind that is missing.
