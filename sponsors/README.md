# Sponsor assets

The README generator reads the ordered list in `sponsors.json`. Each entry has a unique lowercase `id` with letters, digits or hyphens, a destination HTTPS `url`, and localized `name` and `tagline` objects with `zh` and `en` fields. The optional `since` and `until` dates use YYYY-MM-DD. Limit taglines to 18 Chinese or 36 English characters. Other languages fall back to English.

Put cropped vector artwork with outlined text in a directory named after the ID. Supply `light.svg`, `dark.svg` and a monochrome `mono.svg` using currentColor. Run `node scripts/sponsors.mjs` to update the README blocks and cards in [docs/images/sponsors](../docs/images/sponsors/). Each card fits a 160 × 24 logo in a 332 × 76 area with eight pixels of top spacing. The first four entries appear in the README.
