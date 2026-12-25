# Arke Brand Kit

The mark is the **Code Lock**: a padlock filled with ones and zeros. Your words, turned into data that only the right key reads.

## Files

- `logo/svg` and `logo/png`:
  - `arke-icon`: the main logo, on the Graphite tile. `-light` has a light tile.
  - `arke-lockup`: icon and name. `-white` is for dark backgrounds.
  - `arke-wordmark`: the name alone. `-white` is for dark backgrounds.
  - `arke-monochrome`: one color, and the digits are holes. `-white` is for dark backgrounds.
  - `arke-favicon`: a simpler mark with one large 1, 0, 1, for sizes below 64 px.
  - `arke-maskable`: a full square with the mark inside the safe zone.
- `icons`: favicons, `icon-16` to `icon-1024`, Apple touch icon, Android icons and the maskable icon.
- `social`: the avatar and the banner (GitHub, Settings, General, Social preview).
- `colors`: `arke-tokens.css` for light and dark, and `tokens.json`.
- `scripts/build.py`: makes everything in `logo`, `icons` and `social`.

## Icon Sizes

| Size | File | Notes |
| --- | --- | --- |
| 16, 32, 48 | `icon-*.png`, `favicon.ico` | The simpler mark. The nine digits blur at these sizes |
| 64 to 1024 | `icon-*.png` | The full mark |
| 180 | `apple-touch-icon-180.png` | Square, because iOS rounds the corners |
| 192, 512 | `android-chrome-*.png` | Rounded tile |
| 512 | `maskable-512.png` | Square, for launchers that cut their own shape |

## Colors

| Name | Hex | Use |
| --- | --- | --- |
| Ink | `#16181d` | Digits on the lock, text on light, dark background |
| Graphite | `#2a2e36` | Logo tile |
| Mint | `#3ddc97` | The lock. Protecting, on dark (10.0:1 on Ink) |
| Deep Mint | `#157a4e` | Protecting, on light (4.9:1 on Paper) |
| Amber | `#f2b84b` | Signing, on dark (9.9:1 on Ink) |
| Deep Amber | `#8a5a0b` | Signing, on light (5.5:1 on Paper) |
| Paper | `#f4f6f5` | Light background |
| White | `#ffffff` | Shackle of the lock |

Mint always means protecting and amber always means signing, so that nobody takes one for the other. The logo is never amber.

## Typography

Sora Bold for the name and headings, Manrope for text, IBM Plex Mono for protected text and keys. All three are free under the Open Font License. The logo files contain outlines and need no font.

## Usage

- Keep free space of a quarter of the icon's width around the logo.
- Do not stretch, tilt or recolor it, and add no shadow or gradient.
- Write the name as "Arke".

## Trademark

The Arke™ name and logo are trademarks of this project. The repository's license does not cover them or the image files in this folder, and nobody may use them for another project. See [TRADEMARKS.md](../../TRADEMARKS.md).
