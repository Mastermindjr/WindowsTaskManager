# Homepage data

## Windows interaction timings

The homepage computes medians by machine, tool and operation from `windows-interaction.json`. The same file is available at `/benchmarks/windows-interaction.json`. The default view shows the idle machine.

| Dataset | Hardware | Display | System CPU |
| --- | --- | --- | --- |
| idle | Ryzen 9 9950X desktop | 3840 × 2160, 150%, 165 Hz | About 12% |
| busy | Core i5-13500HX laptop running other applications | 3200 × 1800, 125%, 100 Hz | About 76% |

Both machines used the same Argus release and their native Task Manager, elevated in dark mode with a 1240 × 800 DIP client area. Compare overall CPU usage and the Argus process list against Task Manager Details.

Timing starts at mouse input, process launch or restore. Windows Graphics Capture identifies the first complete frame (`ms`) with process names, PID, CPU and memory, the CPU labels, grid and curve, or the complete services table. Sorting and selection require the new order or selection. Page switches also record settled content (`readyMs`, including the 250 ms slide). Launch and restore record when typed characters appear.

Alternate directions three times and alternate applications over two rounds. Measure each switch, cold launch, relaunch and restore six times and sorting and selection twelve times. Repeat failed batches in full. Cold starts terminate all application processes while preserving the system file cache. Relaunch from the tray for Argus and minimized for Task Manager. Restore after two seconds minimized.

Follow the [interaction comparison method](../../../docs/development/performance/vm.md), export both batches and run `node scripts/site-interaction-data.mjs idle=<tag> busy=<tag>`.

## Demo data

Deterministic noise and occasional spikes produce non-repeating readings with the same initial frame on server and client. Weighted process values sum to system totals. Processes, services, startup items and connections are fictional and use documentation address ranges.

## Supporters

Each entry in `supporters.json` has an `id`, display `name`, profile `url` and a square 256 px `supporters/<id>.webp` avatar. Use `node scripts/supporters.mjs --avatar <id> <image>` to crop and convert an image.

Run `node scripts/supporters.mjs` after edits. It extracts light and dark colors, generates Great Vibes signature outlines and ink bounds at 100 px, and updates the cards in `docs/images/supporters/` and README blocks. Missing glyphs trigger plain text fallback. The generator alone uses the font in `scripts/lib/fonts/` under SIL OFL 1.1 (see `OFL.txt`).
