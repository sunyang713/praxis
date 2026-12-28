# Colour and motion for claim-store interfaces

An interface over a store of claims draws the normal state, accepted and derived, in neutral greys on an achromatic background. It keeps hue for the few states that need attention: a contested claim, a contradiction, and the item in focus. Every state carries a second code that survives the loss of hue: shape, fill, line style, text or position. Lightness carries order and magnitude, and hue carries category. The palette is built in OKLCH, the lightness, chroma and hue form of the Oklab colour space, and checked for contrast, under simulated colour-vision deficiency, and in greyscale. Motion marks a change of state, lasts a few hundred milliseconds, ends on a static frame that encodes the new state, and yields to `prefers-reduced-motion`.

The states are those of [the words of these pages](README.md#words): a claim is accepted, derived, contested, set aside, or in a contradiction, and a claim not yet accepted is neither accepted nor set aside.

## Rules

Each rule is one instruction, then its reason and source. A rule marked "(secondary)" rests on a source that reports another source. A rule marked "(unverified)" rests on a source that this file's author could not fetch.

### Luminance and contrast

1. Give text at least 4.5:1 contrast against its background (3:1 for text of at least 18 pt, or 14 pt bold), and give every mark needed to read a state at least 3:1. WCAG 2.2, the W3C's Web Content Accessibility Guidelines, sets these minima in 1.4.3 and 1.4.11, and §5.5 of FAA-HF-STD-010A, the Federal Aviation Administration's standard for colour in air traffic control displays, requires at least 3:1 for text, symbols and icons against every background under the highest expected ambient light, adding that "several standards say a 7:1 ratio should be provided" [5][1].
2. Check dark-theme text with APCA, the Accessible Perceptual Contrast Algorithm, as well as with the WCAG 2 ratio. The APCA documentation states that WCAG 2 "far overstates contrast for dark colors", and sets Lc 75, in its measure of lightness contrast, as the minimum for body-text columns and Lc 15 as the minimum for any discernible non-text element [6].
3. Place coded marks on an achromatic background, and give any coloured region low chroma and a lightness close to the background's. A colour shifts toward the complement of its surround, most of all when the surround is saturated and close in luminance, so FAA-HF-STD-010A §4.5 requires achromatic backgrounds [1].
4. Build the palette in OKLCH, not HSL. HSL lightness does not match perceived lightness: in HSV, yellow, magenta and cyan look much lighter than red and blue [7][17]. Oklab predicts lightness, chroma and hue, and CSS Color 4 notes that gamut mapping in CIE LCH shifts hues between about 270° and 330°, which OkLCh avoids [7][8].

### Hue as a code

5. Give each hue one meaning, everywhere, and never use a state hue for anything else. FAA-HF-STD-010A §4.4 requires colour meanings to be consistent within a screen, a system and related systems and fixed over time, and the ISA high-performance HMI guidance, the International Society of Automation's guidance on human-machine interfaces, states that "Alarm colors are not used for non-alarm purposes" [1][4].
6. Follow the population stereotypes: red for a contradiction, amber or yellow for a contested claim, blue for advisory or focus, and grey for what the user can ignore. FAA-HF-STD-010A §5.2 fixes red for alarms, orange or amber for alerts, yellow for cautions, blue "only for advisory or informational items" and grey for "items the operator can ignore" [1].
7. Use as few code hues as the states need, never more than about seven. FAA-HF-STD-010A §5.9 allows 24 at most but says "it is best to use the fewest number possible" and lists standards that cap the set at 5 to 8. Healey found that "seven isoluminant colours is the maximum" that still allows rapid and accurate identification [1][13].
8. Choose each code hue from a different named colour category. FAA-HF-STD-010A cites the 11 focal colour names that people name reliably across cultures. Healey found that colour distance, linear separation and colour category all affect search, and that colour category alone does not ensure identification [1][13].
9. Keep pure, short-wavelength blue out of text and thin marks on dark backgrounds, and keep saturated red and blue apart on dark backgrounds. FAA-HF-STD-010A §5.10 forbids colours with CIE 1976 v′ below 0.2 for text, symbols or icons on black, and §4.6 forbids the chromostereopsis that red and blue produce together on a dark ground [1].

### Redundancy

10. Encode every state with at least one channel that does not depend on colour: shape, fill, line style, a text label or position. FAA-HF-STD-010A §4.2 states that colour "shall not be the sole means" of coding critical information, WCAG 2.2 1.4.1 states the same for all information, and Appendix F of NASA-STD-3001, NASA's human-factors standard for spaceflight, requires "an additional cue" for critical information [1][5][2].
11. Use shape, not a lighter or darker version of the same hue, as the redundant channel for a hue code. FAA-HF-STD-010A §4.2.2 forbids brightness as the redundant dimension of a chromatic code, because protans may not see brightness differences that people with normal colour vision see [1].
12. Draw claims that are not yet accepted, or contested, with reduced crispness: a dashed or broken outline. Roth reports that MacEachren et al. (2012) found crispness "the most effective visual variable for representing uncertainty" in point symbols (secondary) [15].

### Greyscale with an accent

13. Draw accepted and derived claims in neutrals, and keep chroma for abnormal states and focus. The ISA high-performance HMI guidance states that "Bright colors are used to draw attention to abnormal situations, not show normal ones", and IBM Carbon, IBM's design system, lets neutral greys separate the interface into zones so that colour stays free to signal meaning [4][20].
14. Use one accent hue for interaction and focus, and give it no state meaning. Carbon makes one blue family "the primary action color" and uses other colours "sparingly and purposefully", and the redesign of Linear, an issue tracker, reduced the blue in its chrome to "a more neutral and timeless appearance" [20][18].
15. Render every screen in greyscale, and confirm that each state is still distinguishable. A greyscale rendering removes hue and leaves only the redundant channels, and Chrome DevTools emulates achromatopsia directly [11].

### Colour-vision deficiency

16. Do not tell two states apart by red against green, and use vermilion for red and bluish green for green. About 1 in 12 men has a colour-vision deficiency, and the most common type confuses red and green; Okabe and Ito recommend vermilion, bluish green and alternating warm and cool hues [9][10].
17. Simulate protanopia, deuteranopia and tritanopia on every screen before release. Chrome DevTools emulates all three under Rendering > Emulate vision deficiencies, and FAA-HF-STD-010A §5.11 requires an assessment of each prospective colour set along confusion lines [11][1].

### Themes

18. Generate the light and the dark theme from one set of OKLCH tokens by recomputing lightness, not by inverting colours. Linear generates both themes from three variables, a base colour, an accent and contrast, and Radix Colors, a colour system for interfaces, assigns each step of a 12-step scale a role and guarantees APCA Lc 60 and Lc 90 for its two text steps on its step-2 background [18][19].
19. Choose the background by the ambient light: near black for dim rooms, a mid or light grey for lit rooms. FAA-HF-STD-010A §5.4 requires a black or grey background, with black below 200 lux and grey at 200 lux or more, because grey reduces glare and gives better recognition of foreground colours [1].
20. In the dark theme, use lighter and less saturated tints of each hue than in the light theme. Material Design 2, Google's design system, states that saturated colours vibrate against dark surfaces and recommends the desaturated 200 tone (secondary) [25].
21. Ship a high-contrast variant and leave the operating system's forced-colours mode in control. Primer, GitHub's design system, provides high-contrast themes and states that forced-colour presentation "should not be overridden to satisfy aesthetic desires" [22].

### Small marks and lines

22. Do not code by hue alone on any mark smaller than about 1° of visual angle, and never by blue, cyan or purple. FAA-HF-STD-010A §4.7 states that colour discrimination becomes harder below about 1° and that colours seen through the short-wavelength cones suffer most, an effect called small-field tritanopia [1].
23. Make a mark that carries a colour code larger than a mark that does not, and draw thin coded lines in dark blue or orange rather than sky blue or yellow. FAA-HF-STD-010A §5.6.2 requires at least 30 arcmin (45 preferred) for symbols whose colour is critical, against 20 arcmin otherwise, and Okabe and Ito recommend the darker pair for thin lines and small objects [1][10].

### Magnitude versus category

24. Encode quantity or order with lightness, and encode category with hue. The sequential schemes of ColorBrewer, Brewer's set of colour schemes for maps, are dominated by "lightness steps" while its qualitative schemes "do not imply magnitude differences", and Roth assigns colour value to ordinal and numerical data and colour hue to nominal data [12][15].
25. Use a diverging scheme only around a meaningful midpoint, with the midpoint light and the two extremes dark in two hues. ColorBrewer defines diverging schemes by equal emphasis on a critical middle value and on both extremes [12].

### Motion

26. Animate only a change of state, and end on a static frame that encodes the new state. Carbon asks what problem each motion solves, and states that "there is always a way to communicate similar messages statically" [21].
27. Keep a transition between 100 and 300 ms, give an entrance a little longer than an exit, and ease entrances out. Nielsen Norman Group recommends about 100 ms for simple feedback, 200–300 ms for larger changes and nothing of 500 ms or more, and Carbon's duration tokens run from 70 ms to 400 ms for interface motion [23][21].
28. Reserve repeating motion or flashing for an unacknowledged contradiction, let the user stop it, and never flash text. Bartram, Ware and Calvert found motion detected better than static codes and some motions more irritating than others; NASA-STD-3001 reserves flashing for events that need immediate attention and requires crew termination after 10 s; WCAG 2.2 2.2.2 requires a stop for motion lasting more than 5 s; FAA-HF-STD-010A §4.9 states that text "shall not flash" [26][2][5][1].
29. Under `prefers-reduced-motion: reduce`, replace movement and scaling with a cross-fade or an instant change. MDN, Mozilla's documentation of the web, states that scaling or panning large objects can trigger vestibular discomfort, and WCAG 2.2 2.3.3 requires that interaction-triggered motion can be disabled [24][5].

### Elegance and restraint

30. Introduce no colour difference for decoration, and make each distinction the smallest one that the user still reads. FAA-HF-STD-010A §4.3 states that colour differences "shall not be introduced solely for aesthetic, stylistic, or decorative purposes", NASA-STD-3001 states that colour "must be used to convey meaning, and not for decoration", and Tufte's principle of the smallest effective difference makes the same demand of graphics (secondary for Tufte) [1][2][16].

## A palette method

1. Fix the ambient condition and choose the background lightness: near black for a dim room, near white or a mid grey for a lit room [1].
2. Build a neutral ramp in OKLCH with chroma 0: background, surface, and one foreground lightness for each neutral state, spaced so that each state mark has at least 3:1 against both background and surface, and text at least 4.5:1 [5].
3. Assign the normal states, accepted and derived, to the strongest neutral, and the waiting and ignorable states, not yet accepted and set aside, to weaker neutrals [4][1].
4. List the states that need attention and assign the fewest hues: here amber for contested, vermilion red for a contradiction and blue for focus. Each hue comes from a different named category [1][13].
5. Fix each hue's lightness so that the hue is distinct from the neutrals and from the other hues in lightness as well as in hue, and lower chroma until the colour lies in the sRGB gamut [7][8].
6. Assign the redundant shape code for every state: fill, outline style, badge or ring [1][15].
7. Run the checks: the WCAG 2 ratio and the APCA Lc of every token against background and surface; the closest pair of state colours under simulated protanopia, deuteranopia and tritanopia; and a greyscale rendering of a screen that shows every state [5][6][11].
8. Repeat steps 1 to 7 for the second theme from the same token names, recomputing lightness rather than inverting [18].

### The application's palette

`src/wui/tokens.css` states the application's palette, and the docs site reads the same file. Each colour token is `oklch(L C H)`. The light theme states every token, and the dark theme and the variants for `prefers-contrast: more` restate lightness and chroma under the same names and keep each hue, as rule 18 requires. Each token has one role, and the role sets the least figure that the token reaches against every ground:

| Role | Tokens | What the role draws | Least ratio and Lc | With more contrast |
|---|---|---|---|---|
| Ground | `--paper`, `--surface` | The page, and the fill of a box, a control and the pane | — | — |
| Tint | `--tint` | The half fill of a contested claim | — | — |
| Text | `--ink`, `--muted` | Text, and the outline of an accepted or derived claim; `--muted` draws secondary text and a set-aside claim's text | 4.5 and Lc 75 | 7 and Lc 75 |
| Faint | `--faint` | The outline of a claim not yet accepted or set aside, a line whose rule does not support its conclusion, and an action after the position | 3 and Lc 15 | 4.5 and Lc 15 |
| Code | `--no` | A contradiction alone: its outline, its glyph ⊥ and its digit | 4.5 and Lc 15 | 7 and Lc 15 |
| Mark | `--mixed`, `--focus` | A contested claim's dashed outline, and the ring of the focus | 3 and Lc 15 | 4.5 and Lc 15 |
| Hairline | `--rule` | The edges of the controls and the separators, which tell no state | — | — |

`--yes` and `--you` are the docs site's, and no sheet of the application uses them.

Each figure comes from rule 1 or rule 2. Text reaches 4.5:1 and Lc 75 because the person reads it as body text. `--no` reaches 4.5:1 because it draws a glyph and a digit, which WCAG 2.2 counts as text, and Lc 15, the APCA figure for a discernible non-text element, because a glyph is no column of body text. `--faint` reaches 3:1, the least for a mark by rule 1 and the floor that FAA-HF-STD-010A §5.5 sets for any text, symbol or icon [1]. A claim dimmed by the focus is drawn in `--faint`, so dimming lowers the contrast of its text to 3:1 and no further: the section on low-contrast greys admits a low-contrast grey for what the person can ignore, and 3:1 is the least that rule 1 gives anything drawn. With more contrast, each ratio rises one step, 3 to 4.5 and 4.5 to 7, the figure that FAA-HF-STD-010A reports several standards set [1].

The program `colour`, `colour/src/main.rs`, computes every figure of this section. It reads the tokens' sheet and the sheets that draw with the tokens, pairs each token that a sheet draws a text or a mark with against each token that a sheet fills a ground with, in each of the four themes, and fails when:

- a pair misses the least figure of its role (rules 1 and 2);
- a sheet states a colour that is no token, holds a token in a custom property of its own, draws with a token in a way that its role does not allow, or sets an opacity other than 0 or 1, which would draw a colour that no token states;
- a token lies outside sRGB, changes its hue between themes, or is chromatic in one theme and neutral in another, or a ground has chroma (rules 3, 4 and 18);
- a hue is not lighter and less saturated in a dark theme than in the light theme of the same contrast (rule 20);
- two of the tokens that tell a state differ by less than 0.02 in Oklab under normal vision, the difference that CSS Color 4 takes as just noticeable [8];
- the sheets use more than seven hues (rule 7), or a hue has a CIE 1976 v′ under 0.2 in a dark theme (rule 9);
- a rule that draws a state with a `box-shadow` or a gradient draws it with nothing that forced colours keep: an outline, a border, a text decoration, a weight, or text (rule 21);
- a duration lies outside 100 to 300 ms, or an animation repeats (rules 27 and 28).

`colour` takes the WCAG 2 ratio from `Wcag21RelativeContrast` of palette 0.7.7, a Rust library for colour [30], and computes each figure from the colour rounded to 8 bits in each sRGB channel, the colour that an sRGB display shows. The APCA Lc follows the constants of APCA-W3 0.0.98G-4g, and a negative Lc is light text on a dark ground [29]. Each simulation of colour-vision deficiency applies the matrix of Machado, Oliveira and Fernandes for severity 1 to linear sRGB [28], greyscale draws each colour as the grey of its relative luminance, and the distance between two colours is their Euclidean distance in Oklab. From the repository's root, after `make`, the command

```sh
target/release/colour src/wui/tokens.css scene/src/app.css scene/src/views/approach.css scene/src/views/deduction.css scene/src/views/dispatch.css scene/src/views/elimination.css scene/src/views/river.css scene/src/views/terrain.css
```

prints the four tables below: each token in each theme, with the sRGB colour that it draws; the WCAG 2 ratio and the APCA Lc of each pair, with the least figure of the role of the pair's first token; the closest pair of the tokens that tell a state under each vision, with their distance in Oklab; and each hue, with its v′ in the two dark themes.

| Token | Role | Light | Dark | Light, more contrast | Dark, more contrast |
|---|---|---|---|---|---|
| `--paper` | ground | `oklch(0.965 0 0)` `#f3f3f3` | `oklch(0.205 0 0)` `#171717` | `oklch(0.965 0 0)` `#f3f3f3` | `oklch(0.205 0 0)` `#171717` |
| `--surface` | ground | `oklch(1 0 0)` `#ffffff` | `oklch(0.24 0 0)` `#1f1f1f` | `oklch(1 0 0)` `#ffffff` | `oklch(0.24 0 0)` `#1f1f1f` |
| `--tint` | tint | `oklch(0.955 0.035 75)` `#feedd7` | `oklch(0.26 0.03 75)` `#2d2213` | `oklch(0.955 0.035 75)` `#feedd7` | `oklch(0.26 0.03 75)` `#2d2213` |
| `--ink` | text | `oklch(0.22 0 0)` `#1b1b1b` | `oklch(0.94 0 0)` `#ebebeb` | `oklch(0.22 0 0)` `#1b1b1b` | `oklch(0.94 0 0)` `#ebebeb` |
| `--muted` | text | `oklch(0.4 0 0)` `#484848` | `oklch(0.88 0 0)` `#d7d7d7` | `oklch(0.4 0 0)` `#484848` | `oklch(0.88 0 0)` `#d7d7d7` |
| `--faint` | faint | `oklch(0.62 0 0)` `#868686` | `oklch(0.57 0 0)` `#777777` | `oklch(0.53 0 0)` `#6c6c6c` | `oklch(0.66 0 0)` `#929292` |
| `--rule` | hairline | `oklch(0.87 0 0)` `#d4d4d4` | `oklch(0.34 0 0)` `#383838` | `oklch(0.62 0 0)` `#868686` | `oklch(0.55 0 0)` `#717171` |
| `--no` | code | `oklch(0.5 0.18 28)` `#b3241f` | `oklch(0.68 0.16 28)` `#ea6b5e` | `oklch(0.36 0.13 28)` `#721310` | `oklch(0.79 0.11 28)` `#f99f93` |
| `--mixed` | mark | `oklch(0.57 0.11 75)` `#9d6d1c` | `oklch(0.78 0.1 75)` `#ddae6c` | `oklch(0.48 0.09 75)` `#7b5518` | `oklch(0.7 0.09 75)` `#bf965d` |
| `--focus` | mark | `oklch(0.45 0.14 255)` `#0c54a0` | `oklch(0.72 0.11 255)` `#74a7e8` | `oklch(0.45 0.14 255)` `#0c54a0` | `oklch(0.72 0.11 255)` `#74a7e8` |
| `--yes` | docs site | `oklch(0.53 0.1 150)` `#3c7c4c` | `oklch(0.72 0.09 150)` `#7bb587` | `oklch(0.53 0.1 150)` `#3c7c4c` | `oklch(0.72 0.09 150)` `#7bb587` |
| `--you` | docs site | `oklch(0.52 0.12 255)` `#346aac` | `oklch(0.71 0.09 255)` `#7ba4d9` | `oklch(0.52 0.12 255)` `#346aac` | `oklch(0.71 0.09 255)` `#7ba4d9` |

| Token on ground | Light | Dark | Light, more contrast | Dark, more contrast | Least, by rules 1 and 2 |
|---|---|---|---|---|---|
| `--ink` on `--paper` | 15.52, Lc 97.0 | 15.04, Lc -93.8 | 15.52, Lc 97.0 | 15.04, Lc -93.8 | 4.5 and Lc 75; 7 with more contrast |
| `--ink` on `--surface` | 17.22, Lc 104.1 | 13.83, Lc -92.9 | 17.22, Lc 104.1 | 13.83, Lc -92.9 | 4.5 and Lc 75; 7 with more contrast |
| `--ink` on `--tint` | 15.02, Lc 94.8 | 13.05, Lc -92.1 | 15.02, Lc 94.8 | 13.05, Lc -92.1 | 4.5 and Lc 75; 7 with more contrast |
| `--muted` on `--paper` | 8.24, Lc 83.9 | 12.46, Lc -81.3 | 8.24, Lc 83.9 | 12.46, Lc -81.3 | 4.5 and Lc 75; 7 with more contrast |
| `--muted` on `--surface` | 9.15, Lc 91.1 | 11.45, Lc -80.3 | 9.15, Lc 91.1 | 11.45, Lc -80.3 | 4.5 and Lc 75; 7 with more contrast |
| `--muted` on `--tint` | 7.97, Lc 81.8 | 10.81, Lc -79.6 | 7.97, Lc 81.8 | 10.81, Lc -79.6 | 4.5 and Lc 75; 7 with more contrast |
| `--faint` on `--paper` | 3.28, Lc 56.9 | 4.00, Lc -29.5 | 4.73, Lc 69.0 | 5.76, Lc -42.6 | 3 and Lc 15; 4.5 with more contrast |
| `--faint` on `--surface` | 3.64, Lc 64.0 | 3.68, Lc -28.6 | 5.25, Lc 76.1 | 5.30, Lc -41.6 | 3 and Lc 15; 4.5 with more contrast |
| `--faint` on `--tint` | 3.17, Lc 54.7 | 3.47, Lc -27.8 | 4.58, Lc 66.8 | 5.00, Lc -40.9 | 3 and Lc 15; 4.5 with more contrast |
| `--rule` on `--paper` | 1.34, Lc 15.6 | 1.53, Lc 0.0 | 3.28, Lc 56.9 | 3.67, Lc -26.8 | none: it tells no state |
| `--rule` on `--surface` | 1.48, Lc 22.8 | 1.41, Lc 0.0 | 3.64, Lc 64.0 | 3.38, Lc -25.9 | none: it tells no state |
| `--rule` on `--tint` | 1.29, Lc 13.4 | 1.33, Lc 0.0 | 3.17, Lc 54.7 | 3.19, Lc -25.1 | none: it tells no state |
| `--no` on `--paper` | 5.93, Lc 73.8 | 5.77, Lc -43.3 | 10.42, Lc 88.0 | 8.89, Lc -62.4 | 4.5 and Lc 15; 7 with more contrast |
| `--no` on `--surface` | 6.58, Lc 81.0 | 5.31, Lc -42.4 | 11.56, Lc 95.2 | 8.17, Lc -61.4 | 4.5 and Lc 15; 7 with more contrast |
| `--no` on `--tint` | 5.74, Lc 71.6 | 5.01, Lc -41.6 | 10.08, Lc 85.9 | 7.71, Lc -60.6 | 4.5 and Lc 15; 7 with more contrast |
| `--mixed` on `--paper` | 4.08, Lc 64.1 | 8.83, Lc -62.0 | 6.00, Lc 75.5 | 6.60, Lc -48.3 | 3 and Lc 15; 4.5 with more contrast |
| `--mixed` on `--surface` | 4.53, Lc 71.2 | 8.12, Lc -61.0 | 6.66, Lc 82.7 | 6.07, Lc -47.4 | 3 and Lc 15; 4.5 with more contrast |
| `--mixed` on `--tint` | 3.95, Lc 61.9 | 7.66, Lc -60.2 | 5.80, Lc 73.4 | 5.73, Lc -46.6 | 3 and Lc 15; 4.5 with more contrast |
| `--focus` on `--paper` | 6.78, Lc 78.4 | 7.20, Lc -52.2 | 6.78, Lc 78.4 | 7.20, Lc -52.2 | 3 and Lc 15; 4.5 with more contrast |
| `--focus` on `--surface` | 7.52, Lc 85.6 | 6.62, Lc -51.2 | 7.52, Lc 85.6 | 6.62, Lc -51.2 | 3 and Lc 15; 4.5 with more contrast |
| `--focus` on `--tint` | 6.56, Lc 76.2 | 6.25, Lc -50.4 | 6.56, Lc 76.2 | 6.25, Lc -50.4 | 3 and Lc 15; 4.5 with more contrast |

| Vision | Light | Dark | Light, more contrast | Dark, more contrast |
|---|---|---|---|---|
| Normal vision | `--faint` and `--mixed`, 0.120 | `--ink` and `--muted`, 0.061 | `--faint` and `--mixed`, 0.104 | `--ink` and `--muted`, 0.061 |
| Protanopia | `--muted` and `--no`, 0.064 | `--ink` and `--muted`, 0.061 | `--ink` and `--no`, 0.083 | `--ink` and `--muted`, 0.061 |
| Deuteranopia | `--no` and `--mixed`, 0.066 | `--ink` and `--muted`, 0.061 | `--muted` and `--no`, 0.077 | `--ink` and `--muted`, 0.061 |
| Tritanopia | `--muted` and `--focus`, 0.105 | `--ink` and `--muted`, 0.061 | `--faint` and `--mixed`, 0.094 | `--ink` and `--muted`, 0.061 |
| Greyscale | `--no` and `--focus`, 0.031 | `--mixed` and `--focus`, 0.057 | `--mixed` and `--focus`, 0.028 | `--mixed` and `--focus`, 0.023 |

| Hue | OKLCH hue | v′, dark | v′, dark with more contrast |
|---|---|---|---|
| `--no` | 28° | 0.503 | 0.490 |
| `--mixed` | 75° | 0.519 | 0.518 |
| `--focus` | 255° | 0.399 | 0.399 |

`colour` pairs every token that draws a text or a mark with every ground, so the second table holds pairs that no sheet draws, such as `--focus` on `--tint`. The closest pair under each vision is the pair that most needs its shape code.

The states share hues as follows:

- **Neutral, no hue:** accepted, derived, not yet accepted and set aside. The outline is `--ink` for an accepted or derived claim and `--faint` for a claim not yet accepted or set aside, and a set-aside claim's text is `--muted`, so lightness follows the order of acceptance, as rule 24 requires. Only shape separates accepted from derived.
- **Amber, `--mixed` and `--tint`:** contested alone.
- **Vermilion, `--no`:** a contradiction alone.
- **Blue, `--focus`:** the focus and the keyboard's focus on a button of the deduction, the approach, the dispatch, the river, the terrain, the airframe, the score, or the panel, alone. The pointer over a claim of the hood or a button of the terrain draws a 1 px ring in `--faint`.

Each state has a code in shape, the same on the hood and the deduction where the deduction draws the state:

| State | The hood | The deduction |
|---|---|---|
| Accepted | A 1 px outline in `--ink`, and the glyph ✓ | A bold digit |
| Derived | The outline of an accepted claim with its left side 4 px wide, and the glyph ✓ | A digit of regular weight, with a 2 px bar in `--muted` at its cell's left as tall as its depth |
| Not yet accepted | A 1 px dashed outline in `--faint`, and the glyph ○ | A digit of regular weight drawn as an outline in `--ink` |
| Set aside | A 1 px dashed outline in `--faint` 3 px outside the box, the text in `--muted`, and the glyph ⊖ | A digit drawn as an outline in `--muted` and struck through |
| Contested | A 2 px dashed outline in `--mixed`, the left half of the box filled with `--tint`, and the glyph ± | A 2 px dashed box in `--mixed`, with its left half filled with `--tint` |
| Contradiction | A 2 px outline in `--no`, and the glyph ⊥ in `--no` | A digit in `--no` inside a 2 px box in `--no` |
| Focus | A 1 px ring in `--focus` 4 px outside the box; the box keeps every code of its state | A 1 px ring in `--focus` inside the cell's edge, the rule's lines in `--focus`, or a 1 px ring in `--focus` 3 px outside the goal's frame; the digit keeps every code of its state |

A NOT draws a second line 3 px inside its outline, in the outline's style and colour. The focus dims no claim. A line of the hood is `--ink` and 1.5 px wide when its rule supports its conclusion and `--faint` and 1 px wide when it does not; with a claim in focus, each line of the provenance is `--ink` and 2 px wide. Each outline of a state is a border of the box's `::before`, and each ring is an outline, so forced colours keep both.

The deduction draws the reasoning of its subject with marks that state no claim's state: a 1 px ring in `--muted` around each premise, dashed for a premise beyond the cell's row, column, and box; a line from a premise to the digit that it rules out, `--faint` and 1 px while the step does not support its conclusion and `--ink` and 1.5 px when it does, as a line of the hood; the cell's other digits in `--muted`, struck through in `--ink`, solid where a premise in the cell's row, column, or box holds the digit and dotted where none does; a 5 px dot in `--muted` for each digit that an open cell's row, column, and box leave; a notched corner in `--ink` on each cell that would stop being accepted if the focus were set aside; and a 2 px bar in `--ink` over the cell of the action at the position. The rule's box lines and the goal's frame draw the codes of their states: solid when accepted, in `--ink` for the rule and 1 px in `--muted` for the goal's frame, dashed in `--faint` when not yet accepted, dotted in `--faint` when set aside, dashed in `--mixed` when contested, and in `--no` in a contradiction.

The approach codes each place by the shape of a square, which is the claim itself where the claim waits on other work, and which begins the strip of a claim with text: filled in `--ink` when the claim is accepted, filled on its left half when it is derived, a 2 px outline in `--ink` when it is ready, a 1 px dashed outline in `--faint` when it waits on other work or is set aside, a diamond with a 2 px outline in `--ink` when it is an approval that waits for a person, a 1 px outline around the glyph × in `--ink` when it has a `reject`, a 2 px dashed outline in `--mixed` over a half fill of `--tint` when it is contested, and a 2 px outline in `--no` in a contradiction, with the glyph ⊥ in `--no` before the claim that states it. The text of a claim set aside is in `--muted` and struck through. The focus is a 1 px ring in `--focus` outside the strip or the square, a 1 px dashed ring in `--muted` marks each open claim between the focus and done, and a 1 px ring in `--muted` each claim of its provenance. The line past which a claim is done is 1 px in `--rule`. A line of a goal's critical path is in `--ink`, from 1 to 3.25 px wide by the open work under it, and a line from a premise to the focus is dashed. A goal's bars are `--muted` up to the position and `--faint` after it, and `--ink` where the goal's distance changed.

The dispatch draws the same codes on its own marks. A vehicle's disc, a dot of reach, and a dot of an earlier report are filled in `--ink` or `--muted` when accepted; a delivery's square, a route's diamond, and a word of the key are solid in `--ink`, and the map's frame is 1 px and solid in `--muted`, with a left side 4 px wide when derived where the mark has one; a mark not yet accepted is dashed in `--faint` and hollow; a mark set aside is dotted in `--faint`; a contested mark is dashed in `--mixed` with its left half in `--tint`; and a mark in a contradiction is in `--no`. A token of a card or of an order is bold when accepted, of regular weight when derived, underlined with a dashed line in `--faint` when not yet accepted, struck in `--muted` when set aside, boxed with a dashed line in `--mixed` when contested, and boxed in `--no` in a contradiction. A route is a line in the same codes, 2 px in `--ink`, 1 px and dashed in `--faint`, dotted, dashed in `--mixed`, or in `--no`. A NOT is a ring marked ⊥, dashed in `--faint` until a trusted key signs exit 0 on it, solid in `--muted` when proved, and 2 px in `--no` when its claims are all accepted. A range is a 1 px ring in `--muted`, a track is a hairline in `--rule` that tells no state, a split between two reports of one vehicle is a dashed line in `--mixed` or `--no`, a premise of the subject has a 1 px ring or underline in `--muted`, the focus has a 1 px ring in `--focus`, and the claim of the action at the position has a 2 px bar in `--ink`.

The river codes each state by the edge of a box: a 2 px solid edge in `--ink` for a figure accepted on a `sign`, a 1 px solid edge in `--ink` for a derived value, a 1 px dotted edge in `--faint` with no fill for a cell not yet accepted, the same edge struck through by a 1 px line in `--muted` for a cell set aside, a 2 px dashed edge in `--mixed` over a half fill of `--tint` for a contested figure, and a 2 px solid edge in `--no` for a cell in a contradiction. A derived value that rests on a contested figure has a 1 px dashed edge in `--ink`, so amber stays on the contested figure alone. What a month earns has rounded upper corners and stands on the month's left, and what it spends is square and stacked on its right, so income and expense differ by shape and place and not by hue. A check is a line: 2 px in `--muted` when accepted, 1 px in `--muted` when derived, 1 px dotted in `--faint` when not yet accepted or set aside, 2 px dashed in `--mixed` when contested, and 3 px in `--no` in a contradiction. A NOT is the glyph ⊥ in `--faint`, and bold in `--no` when it is a contradiction. The name of a formula draws the same codes in its underline. The focus is a 1 px ring in `--focus` 2 px outside the box; a 1 px ring in `--muted` marks each premise of the subject's step; a line runs from each premise to the subject, `--faint` and 1 px while the step does not support its conclusion and `--ink` and 1.5 px when it does; a fill of `--faint` marks each cell that would stop being accepted if the focus were set aside, with a corner in the system's text colour under forced colours; and a 2 px bar in `--ink` marks the cell of the action at the position.

The terrain draws each state of a statement with a shape of its own: a disc filled by a 7 px border in `--ink` when a trusted school holds it, a 2 px ring in `--ink` with a dot when it follows by a valid argument, a 1 px dashed ring in `--faint` when it is not yet accepted, a 1 px dotted ring in `--faint` with a 2 px bar in `--muted` when it is set aside, a 2 px dashed ring in `--mixed` with its left half in `--tint` when it is contested, and a square turned to a diamond with its border in `--no` when it is in a contradiction; the focus is a 1 px ring in `--focus` 4 px outside the mark. Its other marks state no claim's state on their own: a fault line is a zigzag, dotted and 1 px in `--faint` while its positions are not all accepted and solid and 2 px in `--no` when they are in a contradiction; a tick toward a school is 2 px in `--ink` while the view trusts the school and 1 px in `--faint` while it does not; a 1 px ring in `--muted` marks each premise of the subject's argument and a double ring in `--muted` its conclusion; and a line of an argument is 1.5 px and solid in `--ink` from an accepted premise of a proved argument, and broken in the middle and dashed in `--faint` from a premise not accepted.

The airframe draws each state on the outline of the part's own shape: a 2 px solid outline in `--ink` when accepted, a solid outline in `--ink` with its left side 4 px wide when derived, a 1 px dashed outline in `--faint` when not yet accepted, a 1 px dotted outline in `--faint` with its text struck in `--muted` when set aside, a 2 px dashed outline in `--mixed` with its left half in `--tint` when contested, and a 2 px outline in `--no`, with its text in `--no`, in a contradiction. A rotor, a motor, a ring of thrust, the largest propeller, and the dial are discs; a pack, its energy, a chip, a bar, a line across, a token, and a rule are boxes; and an arm, an arc, and a needle are lines in the same codes: 2 px and solid in `--ink` when accepted, dashed in `--ink` when derived, dashed in `--faint` when not yet accepted, dotted in `--faint` when set aside, dashed in `--mixed` when contested, and solid in `--no` in a contradiction. A limit's line across is 1 px wide, and it, a column's frame, and the dial are in `--muted` when accepted. A NOT is a dotted line in `--faint` through the places of its premises, and a dashed 2 px line in `--no` when its claims are all accepted. The focus is a 1 px ring in `--focus` 4 px outside the mark, and a line in focus is 6 px wide; a premise of the subject's step has a 1 px ring in `--muted`, the subject a double ring in `--muted`, the claim of the action at the position a 3 px bar in `--ink` under it, and a notched corner in `--ink` marks each part that would stop being accepted if the focus were set aside. The dial's minutes are hairlines in `--rule`.

The score draws each state on the outline of a mark or in the style of a line. A piece is a mark 14 px high with round ends: filled by a 7 px border in `--ink` when a trusted key signed it, a 2 px ring in `--ink` with a dot when it is derived, a 1 px dashed ring in `--faint` when it is not yet accepted, a 1 px dotted ring in `--faint` with a 2 px bar in `--muted` when it is set aside, a 2 px dashed ring in `--mixed` with its left half in `--tint` when it is contested, and a square with a 2 px border in `--no` in a contradiction. A wish is hollow, 22 px high, with a flag in `--ink`: its ring is 1 px and solid in `--ink` when accepted, with a left side 4 px wide when derived, 1 px and dashed in `--faint` when not yet accepted, 1 px and dotted in `--faint` when set aside, 2 px and dashed in `--mixed` when contested, and a square of 2 px in `--no`, with its flag in `--no`, in a contradiction. A reading, an appointment, a day, a garment's name, a fact, and a rule are tokens in a box: 1 px and solid in `--ink` when accepted, with a left side 4 px wide when derived, 1 px and dashed in `--faint` when not yet accepted, 1 px and dotted in `--faint` with the text struck in `--muted` when set aside, 2 px and dashed in `--mixed` with the left half in `--tint` when contested, and 2 px in `--no` with the text in `--no` in a contradiction. A garment's line is from 1 to 5 px wide by the garment's warmth, a magnitude that tells no state, and its style codes the state of the statement of that warmth: solid in `--ink` when accepted, dashed in `--faint` when not yet accepted, dotted in `--faint` when set aside, dashed in `--mixed` when contested, and solid in `--no` in a contradiction; a garment with no statement of warmth has a hairline in `--rule`. The laundry is a double bar 4 px wide in `--ink` when accepted, 2 px and dashed in `--faint` when not yet accepted, 2 px and dotted in `--faint` when set aside, 3 px and dashed in `--mixed` when contested, and 3 px in `--no` in a contradiction. A NOT is the sign ⊥ in a box: dashed in `--faint` until it is accepted, solid in `--muted` when accepted, and bold in a 2 px box in `--no`, with a 1.5 px line in `--no` to each of its premises that the sheet draws, when its claims are all accepted. The line, the laundry, and the sign draw a derived claim as an accepted one. The bar lines of the days are hairlines in `--rule`, dashed between the leaves of a forked day. A 1 px ring in `--muted` marks each premise of the subject's step, a double ring in `--muted` the subject where it is not in focus, and a 1 px ring in `--focus` 4 px outside the mark the focus.

The panel draws each state of a statement as a lamp 44 px across: a 1 px dashed ring in `--faint` when it is not yet accepted, a disc filled by a 22 px border in `--ink` when a trusted key signed it, a 3 px ring in `--ink` around a disc of 16 px when it is derived, a 1 px dotted ring in `--faint` with a 2 px bar in `--muted` when it is set aside, a 2 px dashed ring in `--mixed` with its left half in `--tint` when it is contested, and a square turned to a diamond with a 3 px border in `--no` when it is in a contradiction. Each lamp states its state in words under its statement, in `--muted`. A switch states no claim's state: its track is 1 px and dashed in `--faint` with a hollow knob in `--muted` at its left while the view does not trust the key, and 2 px and solid in `--ink` with a filled knob at its right while it does. A 1 px ring in `--muted` marks each statement that the focus rests on, and a 1 px ring in `--focus` 4 px outside the lamp the focus.

Three codes tell what failed, and none is a hue:

- A `sign` of exit 1: the glyph ✗ before its text, on the hood and in the pane, and a cross × on the timeline, where a `sign` of exit 0 is a disc and the action that wrote a claim a square. A tick is `--ink` up to the position and `--faint` after it.
- A query's error: the glyph ✗ before its text.
- `stopped-accepted`: a dashed ring in `--ink`, as the next table states.

Changes over time add no hue. An item that enters fades in, and an item that leaves fades out. Each mark of a change is a 3 px ring 2 px outside each item that shows the key, drawn once at full colour and faded out, with no movement and no repeat. The custom properties `--enter` and `--leave` of `scene/src/app.css` set the durations.

| Change | Mark | Motion | Static end state | Reduced motion |
|---|---|---|---|---|
| Entered | `entered` | A fade in over 250 ms, eased out | The state's mark | Instant |
| Left | `left` | A fade out over 150 ms, eased in, then removal | Removed | Instant |
| Became accepted | `became-accepted` | A ring in `--ink`, faded out over 250 ms, eased out | The accepted mark | The same fade |
| Stopped being accepted | `stopped-accepted` | A dashed ring in `--ink`, faded out over 250 ms | The mark of the new state | The same fade |
| Became contested | `became-contested` | A dashed ring in `--mixed`, faded out over 250 ms | The contested mark | The same fade |
| Entered a contradiction | `entered-contradiction` | A ring in `--no`, faded out over 250 ms | The contradiction's mark | The same fade |
| Left a contradiction | `left-contradiction` | A ring in `--ink`, faded out over 250 ms | The mark of the new state | The same fade |

A change of an outline's or a text's colour, such as an outline that turns from `--faint` to `--ink`, takes 250 ms, eased out. A line of the deduction is drawn from its premise to its digit over `--enter`, eased out, when it enters, and a digit that opens into its keypad moves and shrinks to its place over `--enter`; under `prefers-reduced-motion: reduce`, the line appears whole and the digit moves at once. Under `prefers-reduced-motion: reduce`, the renderer adds and removes each item at once and the sheet stops every transition, so each change of state is instant; each ring of a mark still fades, a cross-fade that moves nothing, as rule 29 allows. No motion repeats, an unacknowledged contradiction's included.

## Where the two traditions disagree

The two traditions are mission-critical guidance, such as FAA-HF-STD-010A, NASA-STD-3001 and the ISA high-performance HMI guidance, and the design systems of current products, such as Carbon, Radix Colors, Material Design and Linear.

- **Low-contrast greys.** Current practice sets secondary text at low contrast: Radix names step 11 "low-contrast text" and guarantees it only Lc 60 [19]. Mission-critical guidance requires at least 3:1 under the worst ambient light, recommends 7:1, and NASA-STD-3001 requires 6:1 for characters [1][2]. The evidence supports the mission-critical side for anything the user must read, because the mission-critical minimum is measured under the brightest expected glare. A low-contrast grey stays admissible for what FAA-HF-STD-010A calls items "the operator can ignore", which is the set-aside state [1].
- **Saturated brand accents.** Product systems spend a saturated accent on primary actions [20]. The high-performance HMI practice keeps bright colour for abnormal states only, and FAA-HF-STD-010A §4.3 states that colour proliferation lengthens search and invites unintended meanings [4][1]. The evidence supports the mission-critical side: an accent may mark focus and interaction, but no state hue doubles as the accent, and the accent stays less salient than a contradiction.
- **Colour for decoration.** Branded surfaces, tinted backgrounds and gradients add colour that encodes nothing. FAA-HF-STD-010A §4.3 and NASA-STD-3001 forbid that use, and §4.5 shows that a coloured surround shifts the colours on it [1][2]. The evidence supports the mission-critical side, and the better product systems have moved the same way: Linear removed blue from its chrome, and Carbon lets neutrals do most of the work [18][20].
- **Animated flourishes.** Expressive motion marks moments of delight [21]. Bartram, Ware and Calvert found that motion captures attention, especially in the periphery, and that some motions distract and irritate more than others; NASA-STD-3001 reserves flashing for immediate action [26][2]. The evidence supports the mission-critical side: in an interface whose motion encodes state, a decorative animation is a false signal. Carbon's own guidance keeps expressive motion for "occasional, important moments" [21].
- **Pure black backgrounds.** Material Design 2 recommends a dark grey surface over black (secondary) [25], while FAA-HF-STD-010A recommends black in dim rooms for dark adaptation and the widest luminance range [1]. The evidence makes the choice depend on ambient light rather than on taste: black for a dim room, grey for a lit one (rule 19).

## The web interface today

[The web interface](23-web-interface.md) draws every colour with a token of [the application's palette](#the-applications-palette). Its page includes `src/wui/tokens.css` and ten sheets: `scene/src/app.css`, which draws the shell, the hood, the controls and the timeline, `scene/src/views/deduction.css`, which draws the deduction, `scene/src/views/approach.css`, which draws the approach, `scene/src/views/dispatch.css`, which draws the dispatch, `scene/src/views/river.css`, which draws the river, `scene/src/views/elimination.css`, which draws the elimination, `scene/src/views/terrain.css`, which draws the terrain, `scene/src/views/airframe.css`, which draws the airframe, `scene/src/views/score.css`, which draws the score, and `scene/src/views/panel.css`, which draws the panel. Every pair of a token and a ground in those sheets meets the figure of its role in each of the four themes, by the tables above, and the states, the marks and the motion are those of the section above. Under `forced-colors: active` the operating system's colours replace the tokens and the system removes each `box-shadow` and gradient [27]; each state keeps its outline or border, its line style and width and its glyph, the deduction keeps its weights, strikes, boxes, rings and lines, and its hollow digit stays hollow in the system's colours.

The application differs from the rules in the following facts.

- Rule 9: a claim in a contradiction that has the focus draws its outline in `--no` inside a ring in `--focus`, so red and blue lie side by side, on a dark ground in the dark themes.
- Rule 12: the deduction draws a digit not yet accepted as a crisp outline, not a dashed one; its hollow is its code.
- Rules 15 and 17: `colour` simulates and greys the tokens, not a screen. No greyscale rendering and no simulation of a screen of the application was made, and no browser drew the application for this page.
- Rule 19: the application takes its theme from `prefers-color-scheme`, which the operating system sets, and not from the ambient light.
- Rule 21: under forced colours, the half fill of a contested claim, the edges of the controls, the underline of a toggle that is on, and the underline of a digit under the pointer are not drawn; a contested claim is then told from a claim not yet accepted by its 2 px outline and its glyph ±. `colour` checks the sheets rule by rule, and no browser in forced colours drew them.
- The score: no browser has drawn the score, and `colour` was not run on `scene/src/views/score.css` for this page, so that sheet's durations, its opacities, and its use of each token by the token's role are checked by reading alone.
- The panel: no browser has drawn the panel, and `colour` was not run on `scene/src/views/panel.css` for this page, so that sheet's durations and its use of each token by the token's role are checked by reading alone.
- Rule 23: in the dark themes, the ring of the focus is a 1 px line in a light blue, the colour that rule 23 advises against for a thin coded line; a dark blue on the dark ground would miss the 3:1 of rule 1. The ring is a code by its place too, outside the box.
- Rule 5, on the docs site: the docs site's sheet, `src/wui/style.css`, reads the same tokens and draws a rejected `sign` and a lost claim in `--no` as well as a contradiction, an accepted claim in `--yes`, and the text of its side links in `--faint`. `colour` does not check that sheet, and [the diagrams](README.md#the-diagrams) of these pages draw an accepted claim in green.

---

## Sources

[1] [FAA-HF-STD-010A, "Color Use in Air Traffic Control System Displays" (2020)](https://rosap.ntl.bts.gov/view/dot/92012/dot_92012_DS1.pdf)
[2] [NASA-STD-3001 Volume 2, Appendix F: Display Standard](https://www.nasa.gov/reference/appendix-f-vol-2/)
[3] [NASA Ames Color Usage Research Lab, "Luminance Contrast Color Guidelines"](https://colorusage.arc.nasa.gov/guidelines_lum_cont.php) (unreachable from this environment; not used for any rule)
[4] [Hollifield, "The High Performance HMI", ISA (2012)](https://www.isa.org/web/acom/article/the-high-performance-hmi)
[5] [W3C, Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
[6] [APCA, "Why APCA"](https://git.apcacontrast.com/documentation/WhyAPCA)
[7] [Ottosson, "A perceptual color space for image processing" (Oklab)](https://bottosson.github.io/posts/oklab/)
[8] [W3C, CSS Color Module Level 4](https://drafts.csswg.org/css-color-4/)
[9] [National Eye Institute, "Color Blindness"](https://www.nei.nih.gov/learn-about-eye-health/eye-conditions-and-diseases/color-blindness)
[10] [Okabe and Ito, "Color Universal Design"](https://jfly.uni-koeln.de/color/)
[11] [Chrome Developers, "What's New in DevTools (Chrome 83)": emulate vision deficiencies](https://developer.chrome.com/blog/new-in-devtools-83)
[12] [Brewer, ColorBrewer: "Scheme types"](https://colorbrewer2.org/learnmore/schemes_full.html)
[13] [Healey, "Choosing Effective Colours for Data Visualization", UBC TR-96-10](https://www.cs.ubc.ca/sites/default/files/tr/1996/TR-96-10_0.pdf)
[14] [Healey, "Perception in Visualization"](https://www.csc2.ncsu.edu/faculty/healey/PP/)
[15] [Roth, "Visual Variables" (after Bertin, "Semiology of Graphics")](https://geography.wisc.edu/cartography/projects/publications/Roth_2015_EG.pdf)
[16] [Tufte, "Visual Explanations" (chapter "The Smallest Effective Difference")](https://www.edwardtufte.com/book/visual-explanations-images-and-quantities-evidence-and-narrative/)
[17] [Stripe, "Designing accessible color systems"](https://stripe.com/blog/accessible-color-systems)
[18] [Linear, "How we redesigned the Linear UI"](https://linear.app/now/how-we-redesigned-the-linear-ui)
[19] [Radix Colors, "Understanding the scale"](https://www.radix-ui.com/colors/docs/palette-composition/understanding-the-scale)
[20] [IBM Carbon, "Color overview"](https://carbondesignsystem.com/elements/color/overview/)
[21] [IBM Carbon, "Motion overview"](https://carbondesignsystem.com/elements/motion/overview/)
[22] [GitHub Primer, "Color considerations"](https://primer.style/accessibility/color-considerations)
[23] [Nielsen Norman Group, "Executing UX Animations: Duration and Motion Characteristics"](https://www.nngroup.com/articles/animation-duration/)
[24] [MDN, "prefers-reduced-motion"](https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion)
[25] [Material Design 2, "Dark theme"](https://m2.material.io/design/color/dark-theme) (page did not render; content from search results)
[26] [Bartram, Ware and Calvert, "Moving Icons, Detection and Distraction" (INTERACT 2001)](https://scholars.unh.edu/ccom/214)
[27] [W3C, CSS Color Adjustment Module Level 1, "Properties Affected by Forced Colors Mode"](https://www.w3.org/TR/css-color-adjust-1/#forced-colors-properties) (not fetched when the section on the web interface was written)
[28] [Machado, Oliveira and Fernandes, "A Physiologically-based Model for Simulation of Color Vision Deficiency", IEEE Transactions on Visualization and Computer Graphics 15(6) (2009)](https://doi.org/10.1109/TVCG.2009.113) (not fetched when the section on the application's palette was written; `colour` holds its matrices for severity 1)
[29] [Somers, APCA-W3, version 0.0.98G-4g](https://github.com/Myndex/apca-w3) (not fetched when the section on the application's palette was written; `colour` holds its constants)
[30] [palette 0.7.7, a Rust library for colour](https://docs.rs/palette/0.7.7/palette/) (read from its source)
