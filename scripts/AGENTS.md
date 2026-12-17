# Scripts

See `docs/development/README.md` for commands.

- Use Node ESM (`.mjs`) without Python or .NET dependencies. Put testable logic in `scripts/lib/`, parsing and orchestration in entry points, and Node tests in `scripts/tests/` (`pnpm test`). Keep TypeScript in `release-notes.ts` erasable.
- Preserve bilingual developer prompts through `t(Chinese, English)` from `scripts/lib/console-language.mjs`. Batch scripts use `scripts\lib\console-language.cmd`, `ZH` and `call :say "Chinese" "English"`. Avoid parentheses and redirection characters in messages. Keep lines before `chcp 65001` and after code page restoration ASCII. Generated artifacts follow their own language rules. Keep machine-readable UI and measurement output in English and JSON.
- Use `scripts/lib/owned-test.mjs` for test directories. Follow `tools/window-probe/AGENTS.md` for launching.
- Start machine-changing scripts such as `upgrade-smoke`, `privileged-smoke` and `live-tests` with `requireDisposable()` from `scripts/lib/machine-smoke.mjs`. Run only their script tests on the development machine.
- After changing release behavior run `pnpm release --dry-run`, then rehearse in a temporary clone with an invalid push destination. Never create test tags in the real repository. Use temporary scratchpad keys for signing tests.
- Reject pnpm's automatic `minimumReleaseAgeExclude` additions for packages less than 24 hours old. Revert that version and resolve from the original lockfile.
- Keep reusable checks and generators here or under `tools/` and document them in `docs/development/`.
