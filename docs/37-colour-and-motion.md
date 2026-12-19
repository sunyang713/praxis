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

### Worked example

These values are an example, not a mandate. The figures come from `coloraide` 8.17.3, a Python library for colour: WCAG 2.1 contrast ratios, and Oklab ΔE, the distance between two colours in Oklab, after the library's default `protan`, `deutan` and `tritan` filters. The example reports no APCA figures; a worker runs those with an APCA calculator.

| State | Dark theme | Hex | Ratio on bg | Light theme | Hex | Ratio on bg | Shape code |
|---|---|---|---|---|---|---|---|
| Background | `oklch(0.17 0 0)` | `#0f0f0f` | — | `oklch(0.985 0 0)` | `#fafafa` | — | — |
| Surface | `oklch(0.21 0 0)` | `#181818` | 1.08 | `oklch(0.955 0 0)` | `#f0f0f0` | 1.09 | — |
| Accepted | `oklch(0.93 0 0)` | `#e8e8e8` | 15.56 | `oklch(0.24 0 0)` | `#1f1f1f` | 15.76 | Solid fill, crisp outline |
| Derived | `oklch(0.93 0 0)` | `#e8e8e8` | 15.56 | `oklch(0.24 0 0)` | `#1f1f1f` | 15.76 | Hollow, crisp outline, inference glyph |
| Not yet accepted | `oklch(0.72 0 0)` | `#a4a4a4` | 7.71 | `oklch(0.50 0 0)` | `#636363` | 5.75 | Hollow, dashed outline |
| Set aside | `oklch(0.53 0 0)` | `#6c6c6c` | 3.62 | `oklch(0.63 0 0)` | `#898989` | 3.35 | Hollow, dashed outline, struck through |
| Contested | `oklch(0.84 0.15 80)` | `#fdbe45` | 11.54 | `oklch(0.62 0.13 70)` | `#b77610` | 3.58 | Half fill, dashed outline |
| Contradiction | `oklch(0.64 0.20 28)` | `#ed4b40` | 5.18 | `oklch(0.53 0.19 28)` | `#c22823` | 5.57 | Solid fill, heavy outline, × badge, edge to the other claim |
| Focus | `oklch(0.72 0.13 250)` | `#60aaf3` | 7.75 | `oklch(0.52 0.16 255)` | `#1467c2` | 5.34 | 2 px ring outside the mark; the mark keeps its own state code |

The check results for the example are these:

- The light theme's set-aside grey reaches 3.07:1 on the surface and its contested amber 3.28:1, so both pass the 3:1 non-text minimum but neither passes 4.5:1 for text. Text in those states takes the accepted foreground colour, with the colour on the mark alone.
- The closest pair of state colours under each simulation is the pair that most needs its shape code. In the dark theme it is contradiction and set aside under protanopia (ΔE 0.064); in the light theme, contested and contradiction under deuteranopia (ΔE 0.088), with a luminance ratio of 1.55 between them.
- Focus and not-yet-accepted have nearly equal luminance in both themes (ratio 1.01 dark, 1.08 light), so focus is drawn as a ring and never as a fill.

The states share hues as follows:

- **Neutral, no hue:** accepted, derived, not yet accepted and set aside. Lightness separates the accepted pair from not yet accepted and from set aside, and only shape (solid against hollow, with the inference glyph) separates accepted from derived. The lightness order follows the order of acceptance, so lightness here encodes an order, as rule 24 requires.
- **Amber:** contested alone.
- **Red:** contradiction alone.
- **Blue:** focus alone.

Changes over time add no hue:

| Change | Motion | Static end state | Reduced motion |
|---|---|---|---|
| Entered | Fade in and scale from 0.96, about 200 ms, ease-out | The state's mark, with a `+` badge in a change view | Instant, with the badge |
| Left | Fade out, about 150 ms, ease-in | Removed, or a ghost outline with a `−` badge in a change view | Instant, with the badge |
| Became accepted | Dashed outline closes and fill grows, about 250 ms | Accepted mark | Cross-fade |
| Stopped being accepted | Fill drains and outline breaks, about 250 ms | Not-yet-accepted mark | Cross-fade |

## Where the two traditions disagree

The two traditions are mission-critical guidance, such as FAA-HF-STD-010A, NASA-STD-3001 and the ISA high-performance HMI guidance, and the design systems of current products, such as Carbon, Radix Colors, Material Design and Linear.

- **Low-contrast greys.** Current practice sets secondary text at low contrast: Radix names step 11 "low-contrast text" and guarantees it only Lc 60 [19]. Mission-critical guidance requires at least 3:1 under the worst ambient light, recommends 7:1, and NASA-STD-3001 requires 6:1 for characters [1][2]. The evidence supports the mission-critical side for anything the user must read, because the mission-critical minimum is measured under the brightest expected glare. A low-contrast grey stays admissible for what FAA-HF-STD-010A calls items "the operator can ignore", which is the set-aside state [1].
- **Saturated brand accents.** Product systems spend a saturated accent on primary actions [20]. The high-performance HMI practice keeps bright colour for abnormal states only, and FAA-HF-STD-010A §4.3 states that colour proliferation lengthens search and invites unintended meanings [4][1]. The evidence supports the mission-critical side: an accent may mark focus and interaction, but no state hue doubles as the accent, and the accent stays less salient than a contradiction.
- **Colour for decoration.** Branded surfaces, tinted backgrounds and gradients add colour that encodes nothing. FAA-HF-STD-010A §4.3 and NASA-STD-3001 forbid that use, and §4.5 shows that a coloured surround shifts the colours on it [1][2]. The evidence supports the mission-critical side, and the better product systems have moved the same way: Linear removed blue from its chrome, and Carbon lets neutrals do most of the work [18][20].
- **Animated flourishes.** Expressive motion marks moments of delight [21]. Bartram, Ware and Calvert found that motion captures attention, especially in the periphery, and that some motions distract and irritate more than others; NASA-STD-3001 reserves flashing for immediate action [26][2]. The evidence supports the mission-critical side: in an interface whose motion encodes state, a decorative animation is a false signal. Carbon's own guidance keeps expressive motion for "occasional, important moments" [21].
- **Pure black backgrounds.** Material Design 2 recommends a dark grey surface over black (secondary) [25], while FAA-HF-STD-010A recommends black in dim rooms for dark adaptation and the widest luminance range [1]. The evidence makes the choice depend on ambient light rather than on taste: black for a dim room, grey for a lit one (rule 19).

## The web interface today

[The web interface](23-web-interface.md) draws every state in ink but one: a claim in a contradiction is drawn in `--no`, the one hue that the application's sheets use. The application's page includes the tokens of `src/wui/tokens.css` and two sheets: `scene/src/app.css`, which draws the hood, the controls and the timeline, and `scene/src/views/grid.css`, which draws the grid. The tokens `--yes`, `--mixed` and `--you` are defined in both themes, and no sheet of the application uses them; the docs site's sheet `src/wui/style.css` and its charts use them.

| State | Token, light and dark | The hood | The grid |
|---|---|---|---|
| Background | `--paper`, `#F4F3EF` and `#16181D` | The page under the stage | The page under the board |
| Surface | `--surface`, `#FFFFFF` and `#1E2127` | The fill of each claim's box | No fill |
| Accepted | `--ink`, `#1A1C20` and `#ECEBE7` | A 1 px outline in ink, and the glyph ✓ | A bold digit |
| Derived | `--ink` | The outline of an accepted claim, a 4 px bar in ink inside its left edge, and the glyph ✓ | A digit of regular weight |
| Not yet accepted | `--faint`, `--ink` at 30% and at 32% | A 1 px dashed outline in `--faint`, and the glyph ○ | A digit drawn as an outline in ink |
| Set aside | `--ink`, with the box at opacity .55 | A 1 px dashed outline in ink 3 px outside the box, and the glyph ⊖ | A digit struck through, at opacity .5 |
| Contested | `--ink` | The outline of an accepted claim, and the glyph ± | A wavy underline |
| Contradiction | `--no`, `#B8423A` and `#E07A6F` | A 2 px outline in `--no`, and the glyph ⊥ in `--no` | A digit in `--no`, inside a 2 px box in `--no` |
| Focus | `--ink` | A 3 px outline in ink inside the box, and each claim neither on its provenance nor one level away at opacity .22 | No mark; the pane shows the claim |

Each mark of a change that docs/23 defines has the motion in the next table. Every transition of `app.css` lasts the clock of 300 ms with CSS's default easing, `ease`. Under `prefers-reduced-motion: reduce`, `app.css` removes every transition and animation and the renderer sets the clock to 0, so every change is instant, as rule 29 allows.

| Change | Mark | Motion |
|---|---|---|
| Entered | `entered` | A fade in from opacity 0 over 300 ms, with no scale and no badge |
| Left | `left` | A fade out to opacity 0 over 300 ms, then removal, with no badge |
| Became accepted | `became-accepted` | The outline changes, and a 3 px ring in ink outside the box pulses twice, 300 ms each |
| Stopped being accepted | `stopped-accepted` | The outline changes, and a 3 px ring in `--no` pulses twice |
| Became contested | `became-contested` | A 3 px ring in ink pulses twice |
| Entered a contradiction | `entered-contradiction` | A 3 px ring in `--no` pulses twice |
| Left a contradiction | `left-contradiction` | A 3 px ring in ink pulses twice |

The application differs from the rules in the following facts. Each ratio is a WCAG 2 ratio computed for this page from the hex values of `tokens.css`, with each opacity composited in sRGB over the colour beneath it: a box's fill, `--surface`, over the page, `--paper`.

- Rule 1: the dashed outline of a claim not yet accepted, in `--faint`, has about 1.9:1 against the box's fill and the page in the light theme and 2.6:1 in the dark theme, under the 3:1 for a mark.
- Rule 1: the text of a set-aside claim on the hood, at opacity .55, has about 3.9:1 against its box in the light theme, under 4.5:1 for text; in the dark theme it has 5.0:1.
- Rule 1: with a claim in focus, the text of each claim at opacity .22 has about 1.6:1 against its box in the light theme and 1.9:1 in the dark theme.
- Rule 1: a line of the hood whose rule does not support its conclusion is ink at opacity .18, about 1.4:1 against the page in the light theme and 1.7:1 in the dark theme.
- Rules 2, 15 and 17: no test and no page of the repository records an APCA figure, a greyscale rendering, or a simulation of colour-vision deficiency. Docs/23 records one WCAG 2 figure, at least 3:1 for each digit of the grid.
- Rule 3: the backgrounds are tinted. The red, green and blue of `--paper` differ by up to 5 of 255 in the light theme and 7 in the dark theme, and those of the dark `--surface` by 9; the light `--surface` is white.
- Rules 4 and 18: `tokens.css` states each token as a hex value in each theme, and no OKLCH value or computation of lightness relates the two themes.
- Rule 5: `--no` has four meanings: a claim in a contradiction; a `sign` of exit 1, as the text of the sign on the hood and in the pane and as the cross of its tick on the timeline; an error of a query; and the ring of `stopped-accepted`. Docs/23 names `--no` "the one accent … for what failed or is in a contradiction".
- Rules 6 and 12: a contested claim has no hue, and on the hood it keeps the crisp outline of an accepted claim, with the glyph ± as its only code. The grid gives it a wavy underline.
- Rule 14: focus has no accent hue: the hood draws it as a 3 px outline in ink. The rule `.node.focus` follows `.node.derived`, `.node.not` and `.node.contradiction` in `app.css` at the same specificity, so a claim in focus loses the bar of a derived claim, the double line of a NOT and the outline in `--no` of a claim in a contradiction, and keeps its glyph.
- Rule 21: the application has no high-contrast variant, and no sheet has a `forced-colors` or a `prefers-contrast` query. The hood draws each outline of a box as a `box-shadow` and the cross of a tick as a gradient, and forced-colours mode sets `box-shadow` and a gradient's `background-image` to none [27].
- Rule 27: an entrance and an exit both last 300 ms with the easing `ease`, so the entrance is not longer than the exit and is not eased out.
- Rules 27 and 28: each of the five marks that pulse pulses twice, 600 ms in all, over 300 ms and over the 500 ms that Nielsen Norman Group advises against; and the repeat is used for each of those changes, not only for a contradiction.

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
