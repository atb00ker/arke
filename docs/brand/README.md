# Arke Brand Kit

The mark is the **Low Arc**: a padlock whose right half breaks into squares, with one square dropping from the shackle. Your words, scrambled until the right key puts them back.

The main logo has no box behind it. The square version is for sites that ask for a square picture.

## Files

- `logo/svg` and `logo/png`:
  - `arke-icon`: the main logo. The SVG follows the light or dark setting of the viewer. `-light` is for light backgrounds, `-dark` for dark ones.
  - `arke-icon-square`: the logo on a Graphite square.
  - `arke-lockup`: logo and name. `-white` is for dark backgrounds.
  - `arke-wordmark`: the name alone. `-white` is for dark backgrounds.
  - `arke-monochrome`: one color, and the keyhole is a hole. `-white` is for dark backgrounds.
  - `arke-favicon`: a simpler mark with larger squares, for sizes below 64 px.
  - `arke-maskable`: a full square with the mark inside the safe zone.
- `icons`: favicons, `icon-16` to `icon-1024`, Apple touch icon, Android icons and the maskable icon.
- `social`: the square avatar and the banner (GitHub, Settings, General, Social preview).
- `colors`: `arke-tokens.css` for light and dark, and `tokens.json`.
- `scripts/build.py`: makes everything in `logo`, `icons`, `social` and the app files.

## Icon Sizes

| Size | File | Notes |
| --- | --- | --- |
| 16, 32, 48 | `icon-*.png`, `favicon.ico` | The simpler mark |
| 64 to 1024 | `icon-*.png` | The full mark |
| 180 | `apple-touch-icon-180.png` | Graphite square, because iOS does not allow a clear background |
| 192, 512 | `android-chrome-*.png` | Clear background |
| 512 | `maskable-512.png` | Graphite square, for launchers that cut their own shape |

The transparent PNG icons have a thin white edge around the dark parts, so that they stay visible on a dark tab bar or dock. The Android launcher icon keeps its Graphite background, because Android requires one.

## Colors

| Name | Hex | Use |
| --- | --- | --- |
| Mint | `#3ddc97` | The lock and most squares. Protecting, on dark |
| Deep Mint | `#157a4e` | One of the squares. Protecting, on light |
| Graphite | `#2a2e36` | Shackle and dark squares on light backgrounds, app icon background |
| White | `#ffffff` | Shackle and light squares on dark backgrounds |
| Ink | `#16181d` | Keyhole, text on light, dark background |
| Amber | `#f2b84b` | Signing, on dark |
| Deep Amber | `#8a5a0b` | Signing, on light |
| Paper | `#f4f6f5` | Light background |

Mint always means protecting and amber always means signing, so that nobody takes one for the other. The logo is never amber.

## Typography

Sora Bold for the name and headings, Manrope for text, IBM Plex Mono for protected text and keys. All three are free under the Open Font License. The logo files contain outlines and need no font.

## Usage

- Keep free space of a quarter of the mark's width around the logo.
- Do not stretch, tilt or recolor it, or add a shadow or gradient. Use a box only as `arke-icon-square` or in the app icons above.
- Write the name as "Arke".

## Branding Permissions

See [BRANDING.md](../../BRANDING.md) for logo and icon reuse, including in forks.
