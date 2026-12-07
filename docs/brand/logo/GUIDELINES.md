# Myanglish Translator — Logo Usage Guide

## The mark
**Two cards.** A plain Latin **m** card (Myanglish in) passes to the Myanglish Keyboard's **looped m** card (Myanmar out).
The front card *is* the keyboard logo, so the two apps read as one family. Both letters use the keyboard's
30-unit rounded stroke. The cards borrow the familiar translator layout of two overlapping cards, but the letters,
colours and corners are Myanglish's own.

| File | Use |
|---|---|
| `translator-symbol.svg` | Main symbol, colour (app UI, store listing, social avatar) |
| `translator-symbol-small.svg` | **Small-size cut**: back card without its letter, larger front mark. Use at 32 px and below |
| `translator-symbol-black.svg` / `-white.svg` / `-teal.svg` | One-colour versions (both letters knocked out) |
| `translator-symbol-small-*.svg` | One-colour small cuts |
| `translator-horizontal*.svg` | Main lockup: website header, README, Play Store banner |
| `translator-stacked*.svg` | Square-ish spaces: splash screen, posters, feature graphic |
| `web/` | `favicon.ico`, `favicon.svg`, PNG icons, `apple-touch-icon.png`, `site.webmanifest`, `head-snippet.html` |
| `android/` | Adaptive launcher icon: foreground, background, monochrome (themed). Already installed in the app |
| `presentation.html`, `slides/` | Presentation board with mockups |
| `preview.html` | Test sheet (sizes, backgrounds, one-colour, blur) |

## Colour
The same palette as Myanglish Keyboard:

| Name | HEX | RGB | Role |
|---|---|---|---|
| Myanglish Teal | `#006A60` | 0 106 96 | Back card, front-card mark, "translator" in the wordmark |
| Mint | `#9CF2E4` | 156 242 228 | Front card |
| Deep Ink | `#00201C` | 0 32 28 | "myanglish" in the wordmark |

Teal on Mint is 5.0:1. The Mint card is light, so it relies on the Teal mark for its edge on white. That's fine on white
and light grey, but **don't use the colour version on Teal, black or busy photos**. Use the white one-colour version there.

## Clear space
At least **one stroke of the m** (about 12% of the symbol height) on every side.

## Minimum size
- Symbol: 48 px and up full detail. **24–32 px: use the small cut.** At 16 px the small cut still shows two cards.
- Horizontal lockup: 140 px wide (it's 6:1, so it gets small fast). Use the stacked lockup or symbol below that.
- Stacked lockup: 80 px wide.

## Don't
- Swap the cards, change which card is in front, or put the looped m on the back card.
- Recolour the cards outside the palette, add gradients, shadows or outlines.
- Close the gap between the cards. It's part of the mark (8 units on the 256 grid).
- Use the colour version on Teal or dark backgrounds.
- Re-type the wordmark. Always use the outlined files.
- Add a globe, arrows or flags.

## Typography
Wordmark: **Nunito**, lowercase, outlined. "myanglish" in ExtraBold (800) Deep Ink, "translator" in SemiBold (600) Teal.
This matches the keyboard wordmark, which uses the same font in ExtraBold. Nunito is under the SIL Open Font License (`Nunito-OFL.txt`).
For Myanmar text, pair it with **Noto Sans Myanmar** or **Padauk**.

## Android launcher icon
`android/` is copied into `android/app/src/main/res/drawable/`. White background, colour foreground, monochrome
layer for Android 13+ themed icons (registered in both `mipmap-anydpi-v26` files). The mark is 50 dp, which keeps the
sharp card corner inside the 72 dp visible circle (just past the 66 dp safe zone; check on a circle-mask launcher).

## Rebuilding
`python build_logo.py <out-dir> <path/to/Nunito[wght].ttf>`, needs `skia-pathops` and `fonttools`. Then:
`export_variants.py translator-symbol.svg --out-dir web --only square favicon app-icon --icon-bg "#FFFFFF" --icon-fg keep --icon-scale 0.66 --favicon-source translator-symbol-small.svg --web-icons`.

## Open items
- **Trademark:** clearance isn't guaranteed. Run a trademark search and a reverse-image search before launch,
  especially against other translator apps that use the two-card layout.
- **Two m's:** both cards show an m, so the loop alone carries the difference. If testers miss it, try a lighter back m or "Aa" on the back card.
- **Reversed version:** same weight as the colour version; for very small white-on-dark uses, consider thinning it about 3%.
