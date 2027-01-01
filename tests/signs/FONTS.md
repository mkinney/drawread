# The fonts of the sign tests

No font file is in this repository. A run downloads each one once from one commit of its public repository into `target/sign-fonts`, and takes it only with the SHA-256 that stands in [fonts.py](fonts.py). Pictures made with them are not kept here either, but for the small [overview](overview.png).

**All are under the SIL Open Font License 1.1.** The licence file of each font was read at that commit, on 2026-12-29.

| Name in the tests | Font | Kind | Source | Has no sign for |
|---|---|---|---|---|
| `stencil-round`, `stencil-slanted`, `stencil-narrow` | Routed Gothic: regular, italic, narrow | the rounded letters of a lettering stencil; its 1 is one stroke | [dse/routed-gothic](https://github.com/dse/routed-gothic) | G, but `↔` and `℄` are there |
| `mono` | Share Tech Mono | monospace | [google/fonts](https://github.com/google/fonts), `ofl/sharetechmono` | G |
| `geometric` | Poiret One | geometric sans with a circular 0 | the same, `ofl/poiretone` | G |
| `narrow` | PT Sans Narrow | narrow sans | the same, `ofl/ptsansnarrow` | G |
| `plain` | Arimo | plain sans, as wide as Helvetica and Arial | [googlefonts/Arimo](https://github.com/googlefonts/Arimo) | G, but `□` `○` `↔` `℄` are there |
| `serif` | PT Serif | serif | google/fonts, `ofl/ptserif` | G |
| `typewriter` | Courier Prime | typewriter | the same, `ofl/courierprime` | G |
| `stencil-cut` | Allerta Stencil | a stencil with bridges | the same, `ofl/allertastencil` | G, and also `Ø` `°` `±` `#` |
| `hand-1` | Architects Daughter | looks like lettering by hand | the same, `ofl/architectsdaughter` | G |
| `hand-2` | Patrick Hand | looks like lettering by hand | the same, `ofl/patrickhand` | G |
| `signs` | Noto Sans Symbols | has most signs of tolerance frames | the same, `ofl/notosanssymbols` | `□` `↧` `±` `○` `∠` `⟂` `∥` `⌖` `◎` `▽` `℄` |
| `signs-2` | Noto Sans Math | has some of them | the same, `ofl/notosansmath` | `⌳` `⌴` `⌵` `⌮` `⌱` `⌭` `⌖` `⌯` `⌰` `℄`, the letters in circles |
| `signs-3` | Noto Sans Symbols 2 | has some of them | the same, `ofl/notosanssymbols2` | all of G but `□` `○` `⌖` `◎` `▽`, and also `±` |

**G** stands for: `□` `⌳` `⌲` `⌴` `⌵` `↧` `↔` `⌮` `⌱`, the 14 geometric characteristics, the letters in circles, `▽` and `℄`. So no single font has all signs: depth is only in `signs-2`, counterbore and countersink only in `signs`, position only in `signs-3`.

**A sign that a font lacks** is drawn by our own strokes, as wide as the strokes of that font, as CAD programs do it. The book `In fonts.pdf` leaves a gap there.

**Three more faces are no fonts:** `cad`, `cad-slanted` and `cad-narrow` are the single strokes of [letters.txt](letters.txt), as a plotter writes them.

**Six more, for whole dimension texts only** ([text_fuzz.py](text_fuzz.py), [#309](https://github.com/mkinney/pdf2sc/issues/309)). They stand in `MORE` of [fonts.py](fonts.py), come from the same commit, and their licence files were read there on 2026-12-29: SIL Open Font License 1.1, all six.

| Name in the tests | Font | Kind | Source |
|---|---|---|---|
| `narrow-2` | Saira Extra Condensed | very narrow sans | google/fonts, `ofl/sairaextracondensed` |
| `typewriter-2` | Cutive Mono | typewriter with thin strokes | the same, `ofl/cutivemono` |
| `stencil-cut-2` | Stardos Stencil | a stencil with bridges and serifs | the same, `ofl/stardosstencil` |
| `slanted` | Barlow Italic | slanted sans | the same, `ofl/barlow` |
| `hand-3` | Gochi Hand | lettering by hand with a thick pen | the same, `ofl/gochihand` |
| `mono-dot` | IBM Plex Mono | monospace, its 0 has a dot inside | the same, `ofl/ibmplexmono` |

**Not found:** an open geometric font that has a circular 0 and also a 1 of one stroke. `geometric` has the 0; the 1 of one stroke is in `stencil-round` and in the three `cad` faces.

`python3 tests/signs/fonts.py` prints the sum of each file and which signs it has.
