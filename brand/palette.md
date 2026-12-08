# Praxis: colours, type and use

## Colours

| Name | Hex | RGB | Use |
| --- | --- | --- | --- |
| Ink | `#16181D` | 22, 24, 29 | The mark and text on light backgrounds; the background in dark mode. |
| Paper | `#F3F2EE` | 243, 242, 238 | Backgrounds in light mode; the mark and text on dark backgrounds. |
| Vermilion | `#E0452B` | 224, 69, 43 | The accent. Only the conclusion square (∎) of the mark. Never text. |

Contrast (WCAG 2): ink on paper 15.9 : 1. Vermilion is 3.7 : 1 on paper and 4.3 : 1 on ink, which meets the 3 : 1 needed for graphics but not the 4.5 : 1 needed for small text.

In one colour (`mark-mono.svg`, `fill="currentColor"`), the conclusion square takes the same colour as the rest of the mark.

## Typeface

Domitian, by Daniel Benjamin Miller: an open version of Hermann Zapf's Palatino design, built on URW's Palladio.

- The name "Praxis" is set in Domitian Bold.
- The line "The language of knowledge and work." is set in Domitian Regular.
- Every SVG file has its text converted to outlines, so no font is needed to display it.

Licence: SIL Open Font License 1.1. Domitian is also offered under the LaTeX Project Public License 1.3c and the GNU Affero GPL 3 with a font exception. Source: https://ctan.org/pkg/domitian

## The mark

Premises over a line, and the conclusion below it. It is drawn on a 32-unit grid: the two premise bars, the rule and the gaps between them are each 4 units thick, and the conclusion square is 8 units.

## Minimum size

- Mark: 16 px. Every edge lands on a whole pixel at 16, 32 and 64 px. Do not use it smaller.
- Wordmark: 20 px tall, about 103 px wide. Below that, use the mark alone.

## Clear space

Keep empty space on every side equal to the height of the conclusion square:

- Mark: a quarter of its square box, for example 8 px around a 32 px mark.
- Wordmark: a third of the height of the capital P.
