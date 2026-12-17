# Website development

See [README](README.md) and `docs/development/website.md` for architecture and deployment.

## Visual design

- Follow user-approved designs and resources/theme.json. Avoid external design rule sets. Implement reference behavior first and offer colors and type sizes for selection. Avoid oversized neon headlines.
- Keep the logo flat and clear without halos, glow or emitted light. Use one supporter per card.
- Retain the GitHub icon and stars, search, theme, language and download controls in the header. Expand or wrap longer translations.
- Follow Fumadocs Spacious for documentation. Limit src/styles/docs.css overrides to accents, fonts and Chinese typography. Register sidebar icons in pageIcons in scripts/content.mjs and import each in src/lib/source.ts. Use the site layer for homepage CSS and avoid Tailwind utility names like grid and table.

## Demo and localization

- Mirror app wording, columns, interactions and theme tokens in src/components/replica/. Use fictional data and RFC 5737/3849 addresses. Update the demo and MIN in DeskWindow.tsx after major UI or minimum size changes in resources/app.json.
- Chinese strings are translation keys for the replica/i18n JSX runtime. en.ts supplies English and catalog-map.json maps app keys. Cover site-only strings for all languages in src/locales/. Use data-i18n for ambiguous meanings, preserve placeholders and plurals and check globalThis.__argusMissing per language. Register languages in src/lib/languages.ts and retain full native names.
- During tours the window overlay intercepts input. Only clicks, keys or touch take over and pass through. elementFromPoint hits the window. Use elementsFromPoint for underlying controls and real clicks for browser takeover tests.

## Motion and performance

- Keep curve.worker.ts OffscreenCanvas prerendering and per-frame subpixel translation tied to the sample clock. SSR SVG provides first paint and fallback. Compositor SVG translation jumps and per-frame redrawing shimmers.
- End widgets.tsx slideIn on physical pixels and retain will-change layers to avoid blur and jumps. Wrap scrolling motion with overflow clip. Give matching controls on different pages distinct keys. Use outer React ViewTransition for page changes, skip internal documentation transitions and use data-disclose with Disclosure.tsx for details.
- Animate only transform and opacity in decorative loops. Add data-motion and register pauses under [data-still] in global.css. Keep continuous animations outside rounded overflow-hidden containers. Start entrance animations only under open selectors such as .mast-menu[open] .mast-sheet. Combine translation and scaling into one loop per element.
- Use content-visibility auto below the fold. Split dedicated styles across home.css, replica.css and pages.css. Preserve virtualized demo tables and uniform row heights. For loading or motion changes alternate headless runs against previous builds and compare main-thread time per second, longest frame and total blocking time at 4× CPU throttling.

## Preview

Prefer `start-website.bat build` then `preview --port <port>` alongside an existing developer server. For a second dev server follow `docs/development/environment.md` with ARGUS_NEXT_DIR=.next-<name> and another port. Clean up that directory and restore Next.js additions to tsconfig.json include.

Preview affected pages and viewports for local changes. After shared layout, navigation, theme or responsive changes build a preview, run `pnpm --dir website check:browser <preview-url>` and inspect target/official-web/review/ screenshots.
