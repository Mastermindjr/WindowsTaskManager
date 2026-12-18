# Argus Personal maintenance

Argus Personal is a Windows task manager adapted for personal PCs with sensitive data. It should keep useful upstream fixes while giving the owner control over network access, privileges, hardware drivers and system integration. Use this folder when bringing in a new upstream version or rebuilding the fork.

## Maintenance documents

| Question | Where to start |
| --- | --- |
| What did we change and why? | [Change register and implementation map](changes.md) |
| How do we integrate a stable upstream release or recover the fork? | [Merge and reconstruction procedure](merge.md) |
| What evidence do we need before replacing a working copy? | [Validation and release record](validation.md) and [Windows checklist](../../security-review/test-plan.md) |
| How do I use the application? | [Personal edition guide](../guide/personal.md) |

## Decisions to preserve

- **Local by default.** Normal monitoring must work without Internet access. No update polling, telemetry, automatic installer downloads, public proxy routes or remote help assets. User actions, operating system activity and external AI clients need separate review.
- **Explicit permissions.** New installations start in Basic. Preserve user-selected startup behavior on upgrades. A saved profile selects features. Windows authorization, service installation, sensor access and Task Manager replacement each require separate decisions.
- **Reversible integration.** Keep Windows Task Manager available and provide recovery independent of the UI and service. Preserve ordinary monitoring, tray, shortcuts, rules, history, hardware readings and manual diagnostics.
- **Optional hardware access.** Keep fixed PawnIO modules and Windows protections. Compare sensor coverage with HWiNFO on each PC before retiring another monitor. Avoid taking over or removing another application's driver.
- **AI access stays separate.** Keep the desktop MCP contract and saved choice unless reviewed separately. A same-account client may see information collected by an elevated desktop. Switching profiles does not turn sharing off.
- **Maintainable fork.** Keep English documentation and source comments, a multilingual interface, local build tools, notices and useful tests. Do not restore public publishing or unrelated infrastructure with a routine merge.

## Reference point

The application baseline is **0.9.1** at `94f9bc1d13a5075aac6e4f9f84a8ac827a43eedc`. Its upstream ancestor is `cb23ea3087b80a3883da607ca2cd9ab21f02e5e8`. The maintenance branch is `personal`. Earlier work used `docs/english-documentation`. The only configured remote at this review was `origin`. Its `main` branch receives synchronized upstream changes.

These identifiers describe the original baseline. Keep them for reconstruction. Add a dated record for every later integration using the [release record](validation.md#release-record). Always identify a build by its commit and SHA-256 as multiple personal builds can share the same upstream version.

A future **1.0.0** is an example target. Verify its exact upstream revision and release status before using it. A stable version number alone does not establish that the personal controls survived.
