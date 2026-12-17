# Changelog

Follow `docs/development/release.md` for inclusion, language conventions, attribution and publication.

- Omit comparison links from advance entries until the tag exists. Let `pnpm release` complete headings. Finish every language before pushing the tag. Use the appropriate colon width for each language.
- The generator skips `refactor`, `build` and `chore`. Review `git log` for major bundled dependency upgrades under Other and improvements from refactoring under Performance.
- Verify external contributors' GitHub accounts with `gh pr list --state merged`. Commit authors may differ. Omit attribution for maintainers' own pull requests.
- Request an independent read-only review for extensive release preparation. Keep findings and fixes in `archives.local/<date>/`.
