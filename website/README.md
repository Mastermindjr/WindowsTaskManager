# Argus website

The `@argus/website` workspace exports a static Next.js site. [Fumadocs](https://fumadocs.dev) renders the [English documentation](../docs/README.md) with its Spacious layout. The [website and release mirror guide](../docs/development/website.md) covers deployment, routes, search, localization and release manifests.

## Source layout

- `src/app/` defines public routes and language layouts. `src/views/` assembles pages. `src/components/` holds shared controls, the homepage and the interactive app replica.
- `src/lib/` and `src/styles/` contain site data, links, design tokens and styles. The replica uses `resources/theme.json`, mapped app translations and site-specific strings from `src/locales/`.
- [Homepage data](src/data/README.md) describes the measured interaction times and simulated readings.
- `scripts/` verifies releases, prepares documentation, builds the mirror, applies content security policy and checks previews. Generated files in `content/` and `public/assets/` stay out of version control.

## Interactive demo

Use More actions to export processes, services, startup items or connections to CSV. History starts at five minutes. Overlay readings, add tracks or select a time range to inspect processes. Scrolling zooms around the pointer and pauses live tracking. The chart and time navigator share timestamps.

Enable desktop and taskbar monitors under Widgets. Hover over the hidden tray icon to see readings or right-click for quick controls. Click inside the window for wallpaper-tinted Mica and outside to restore the theme background. Drag the title bar or double-click to maximize and restore.

## Local development

Install Git and pnpm, fetch stable tags with `git fetch --tags` and allow access to GitHub Releases for the first run. Later runs reuse verified release data. From the repository root run `start-website.bat`, or run `pnpm install --frozen-lockfile` followed by `pnpm site:dev` on other platforms. Press Ctrl+C to stop.

| Argument | Effect |
| --- | --- |
| `--open` | Open the browser |
| `--port 4400` | Select a port |
| `--host` | Preview over the local network |
| `build` | Export the site, search index and mirror to `target/official-web/dist/` |
| `preview` | Serve the latest build, optionally with `--port` |
| `check` | Check TypeScript and static output |

The server reloads changed pages, components and styles. Changes to preparation scripts restart only the data process. Local builds and previews share generated content and use the working tree for development pages. Deployments pin `ARGUS_DOCS_DEV_REF` to the chosen main commit.

Run `pnpm --dir website check:browser <preview-url>` in a built preview to check theme and language persistence, the demo, navigation, version switching and search at 1440, 768 and 390 px. Screenshots go to `target/official-web/review/`. Set `CHROME_PATH` if Chrome or Edge cannot be located.
