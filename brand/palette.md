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

## Lock-ups

The mark and the name are always placed by these files, never by eye. Each has a light version and a dark one (`-dark`).

| File | Use | How it is built |
| --- | --- | --- |
| `wordmark.svg` | The main lock-up, wherever the name appears with the mark. | The mark's ink is as tall as the capitals, and its ∎ sits on the baseline. The gap between mark and name is one ∎, a third of the capital height. |
| `lockup-line.svg` | With the line, for a site header or a title slide. | The mark spans from the top of the capitals to the baseline of the line. The line is Domitian Regular at 22% of the name's type size. One ∎ separates the name's baseline from the line's capitals, and the mark from the text. |
| `lockup-stacked.svg` | Square spaces, such as a profile picture with the name, or a sticker. | The mark, twice the capital height, centred over the name with two ∎ between them. |
| `mark.svg` | Icons, favicons, and places where the name is already shown. | |

`social.svg` (1280 × 640) is the main lock-up with the line below it, centred.

## Hero banner

- `hero.svg` and `hero-dark.svg`, 1600 × 600: the name and the line on the left, and the mark on the right, as tall as the text from the top of the capitals to the baseline of the line.
- `hero-animated.svg` and `hero-animated-dark.svg`: the same banner, with the mark built once in about a second. First the premises, then the rule, then the ∎ drops into place. The animation is CSS inside the file, with no script, and its last frame is identical to `hero.svg`. Where the viewer asks for reduced motion, the finished banner shows at once.
- Timing: the premises start at 0.15 s and 0.27 s, each growing from its left end for 0.26 s; the rule starts at 0.5 s and grows for 0.32 s; the ∎ starts at 0.86 s and falls into place over 0.24 s. Easing `cubic-bezier(.2,.7,.2,1)`.
- For PNG exports use `hero.svg` and `hero-dark.svg`. An exporter may capture the animated file's first frame, which has no mark.

## Minimum size

- Mark: 16 px. Every edge lands on a whole pixel at 16, 32 and 64 px. Do not use it smaller.
- Wordmark: 20 px tall, about 103 px wide. Below that, use the mark alone.
- Lock-up with the line: 60 px tall, about 272 px wide, which keeps the line at 11 px type or larger. Below that, use the wordmark.
- Stacked lock-up: 40 px tall, about 43 px wide.

## Clear space

Keep empty space on every side equal to the height of the conclusion square:

- Mark: a quarter of its square box, for example 8 px around a 32 px mark.
- Every lock-up: one ∎ of the name, a third of the height of the capital P.
