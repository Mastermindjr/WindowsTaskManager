# Merge an upstream release into Argus Personal

Use a temporary branch based on the latest personal commit. Merge one reviewed upstream revision into that branch, validate it and then fast-forward the personal branch. Run the PowerShell blocks separately from the repository root in the same shell unless the step says otherwise. Stop on any unexpected result or failed command.

## Protect the current version

Check local and remote history before starting. The personal branch may contain unpublished commits. A remote checkout alone may lack the features described in the [change register](changes.md).

```powershell
$personal = 'personal'
git status --short --branch
git diff
git diff --cached
git remote -v
git branch -vv
$before = git rev-parse --verify "refs/heads/$personal"
if ($LASTEXITCODE -ne 0) { throw 'Personal branch missing' }
git merge-base --is-ancestor 94f9bc1d $before
if ($LASTEXITCODE -ne 0) { throw 'Check personal history before continuing' }
```

Preserve uncommitted changes separately. Keep private review notes, settings, credentials and logs out of Git. Use a unique backup name and a private location outside the checkout. The following example uses your home directory. Choose a different destination if it is synced.

```powershell
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$backup = "backup/personal-$stamp"
$file = Join-Path $HOME "argus-personal-$stamp.bundle"
if (Test-Path -LiteralPath $file) { throw 'Choose a new backup name' }
git branch $backup $before
if ($LASTEXITCODE -ne 0) { throw 'Backup branch failed' }
git bundle create $file "refs/heads/$backup"
if ($LASTEXITCODE -ne 0) { throw 'Bundle creation failed' }
git bundle verify $file
if ($LASTEXITCODE -ne 0) { throw 'Bundle verification failed' }
```

The bundle contains committed history reachable from the backup branch. Back up the entire working portable folder, recovery executable, trusted hashes and local data separately. Record the sign-in entry, service state and actual executable paths on each PC. Keep the running installation untouched during integration.

## Pin the upstream revision

Synchronize the fork's `main` with the original project first. Verify the configured remote and compare the candidate commit with the original release. If a separate upstream remote exists later, verify its owner and URL before using it. The local `main` branch can lag behind `origin/main`.

```powershell
git fetch origin
if ($LASTEXITCODE -ne 0) { throw 'Fetch failed' }
git log -8 --oneline origin/main
git tag --list '*1.0.0*'
git log --oneline --left-right "origin/$personal...$personal"
```

Inspect remote-only personal commits before proceeding. Choose the exact reviewed release commit, even if `origin/main` has newer changes. For an annotated release tag, verify the signature against the expected maintainer key when available. Resolve the tag to its commit. Do not assume a tag was mirrored or manufacture a missing tag.

```powershell
$ref = Read-Host 'Reviewed full release commit or verified local tag ref'
if ($ref -notmatch '^(?:[0-9a-fA-F]{40}|refs/tags/[A-Za-z0-9._/-]+)$') { throw 'Unexpected ref' }
$target = git rev-parse --verify "$ref^{commit}"
if ($LASTEXITCODE -ne 0) { throw 'Release commit unavailable' }
git merge-base --is-ancestor $target origin/main
if ($LASTEXITCODE -ne 0) { throw 'Check synchronization and release ancestry' }
$base = git merge-base $before $target
if ($LASTEXITCODE -ne 0) { throw 'No shared history' }
if ($base -eq $target) { throw 'This revision is already integrated' }
git show --no-patch --format=fuller $target
git log --oneline "$base..$target"
git diff --name-status --find-renames $base $target
git diff --name-status --find-renames $base $before
git diff $base $target -- .github scripts packaging Cargo.toml Cargo.lock package.json pnpm-lock.yaml
```

The first comparison lists incoming changes. The second lists the personal changes to preserve. Review build hooks, agent instructions, scripts, dependencies, native binaries and workflows as untrusted input before running anything from the candidate. A clean merge can still reintroduce a removed feature.

## Reconcile the candidate

The existing worktree helper creates a separate checkout below `target/worktrees/`. Use the reviewed helper from the current personal branch. Do not clean the main build tree while this checkout exists.

```powershell
$name = "personal-$stamp"
$candidate = "integration/$name"
node scripts/worktree.mjs add $name $before --branch $candidate
if ($LASTEXITCODE -ne 0) { throw 'Worktree creation failed' }
Push-Location "target/worktrees/$name"
git status --short --branch
git merge --no-ff --no-commit $target
git status
git diff --name-only --diff-filter=U
```

A conflict pauses the merge. Confirm `git rev-parse MERGE_HEAD` equals `$target` before continuing. If there is no merge in progress, diagnose the failed step first. Use `git merge --abort` only inside the candidate to abandon a pending merge after preserving any resolutions you need.

| Conflict area | Resolution |
| --- | --- |
| New code or moved functions | Keep upstream fixes and port personal checks to the new execution paths. Check the UI, backend, service, CLI and restart paths independently. |
| English pages and translated sources | Reconcile upstream English and Chinese changes into one English page. Translate new prose and comments. Update relative paths, anchors, help dispatch and tests. Preserve localized strings and fixtures. |
| Deleted components reappear | Inspect new behavior and shared dependencies. Extract any required fixes or assets before retaining an intentional deletion. Check for renamed replacements. |
| Permissions, drivers or MCP | Preserve the separate consent boundaries. Review changes in schemas, service operations, defaults and returned data. Escalate unresolved policy choices to the owner before accepting them. |
| Versions, settings and storage | Preserve the upstream release version and supported migrations. Review service IPC, history and watch formats. Test upgrading a copy before opening real data. |
| Lockfiles and workflows | Resolve manifests first, reconstruct locks with reviewed tool versions and inspect the resulting graph. Retain required validation and notices. Check triggers before any push. |

Use `git show ":1:path"` for the base, `git show ":2:path"` for Personal and `git show ":3:path"` for the incoming version, substituting the actual file path. A deleted side may have no entry. Avoid blanket selection of either side. Stage reviewed paths individually with `git add -- <path>` or `git rm -- <path>` for a confirmed deletion.

## Validate and promote

Perform the [validation procedure](validation.md) in the candidate. Record differences against both parents, including changes Git merged automatically. Keep the protected backup until both PCs pass.

```powershell
git diff --name-only --diff-filter=U
git diff --cached --check
git diff --cached --stat $before
git diff --cached --name-status $target
git status --short
```

Require zero unresolved conflicts, no unexpected local or staged changes and a reviewed validation record. Create the merge commit only after reviewing the staged result. Build and verify the actual committed revision before promotion. Keep the release record in a subsequent documentation commit if it needs the final merge hash.

```powershell
$subject = "chore: integrate reviewed upstream release into Argus Personal"
pnpm commitlint --message $subject
if ($LASTEXITCODE -ne 0) { throw 'Check commit message' }
git commit -m $subject
if ($LASTEXITCODE -ne 0) { throw 'Merge commit failed' }
git show --no-patch --format="%H %P %s" HEAD
git merge-base --is-ancestor $target HEAD
if ($LASTEXITCODE -ne 0) { throw 'Missing upstream ancestry' }
```

After acceptance, return to the original checkout. Resolve any intervening changes before promotion. The following commands assume the personal branch is still checked out there.

```powershell
Pop-Location
git status --short --branch
if ((git branch --show-current) -ne $personal) { throw 'Wrong checkout' }
if ((git rev-parse HEAD) -ne $before) { throw 'Personal branch moved' }
git diff --quiet
if ($LASTEXITCODE -ne 0) { throw 'Uncommitted edits' }
git diff --cached --quiet
if ($LASTEXITCODE -ne 0) { throw 'Staged edits' }
git merge --ff-only $candidate
if ($LASTEXITCODE -ne 0) { throw 'Review branch divergence' }
git status --short --branch
```

Keep the integration branch until the owner accepts the result. Publishing, pushing and tagging are separate decisions. Never use a release tag as a backup name. For an approved manual release, follow the [personal release procedure](validation.md#publish-a-personal-build).

## Reconstruct when a normal merge is impossible

Prefer restoring the last known personal branch from its private bundle. Inspect it with `git bundle list-heads $file`. In a separate repository, fetch the listed backup ref into a new branch and check out that branch. For example, with the original variables available, run `git fetch $file "refs/heads/${backup}:refs/heads/recovered-personal"`. Verify its tip before following the merge procedure.

If history has been rewritten, use the three historical comparisons below as a porting guide. The first includes the resolutions from the earlier bilingual merge. Git writes binary-safe patches directly, including deletions. Choose a fresh private destination and run these commands where the historical objects exist.

```powershell
$port = Join-Path $HOME "argus-port-$stamp"
New-Item -ItemType Directory -Path $port -ErrorAction Stop
git diff --binary --full-index --output="$port/01-english.patch" cb23ea30 fb3e8170
git diff --binary --full-index --output="$port/02-offline.patch" fb3e8170 a3131489
git diff --binary --full-index --output="$port/03-profiles.patch" a3131489 94f9bc1d
git diff --binary --full-index --output="$port/04-personal.patch" 94f9bc1d $before
git log --first-parent --oneline "94f9bc1d..$before"
```

These patches reproduce the historical application baseline. Review later commits separately, including this folder. In a disposable checkout of the exact old base, check each patch with `git apply --check` and apply with `git apply --index` in order. Compare `git write-tree` with `git rev-parse '94f9bc1d^{tree}'` for exact equality. Do not apply old patches blindly to 1.0.0.

A reconstruction using a temporary Git index and `git apply --cached` reproduced all three intermediate trees. The final reference tree is `da124f1be367c1b816395bbcb4c891618c01c042`. This checks source equality with the old release. Future upstream changes still require review.

The fourth patch captures every committed change since the profiles baseline, including later build fixes and maintenance notes. After verifying the first three patches, use the same disposable checkout to recover the saved tip. If the fourth patch is empty, compare the trees directly.

```powershell
$delta = Join-Path $port '04-personal.patch'
if ((Get-Item -LiteralPath $delta -ErrorAction Stop).Length -gt 0) {
    git apply --index --check $delta
    if ($LASTEXITCODE -ne 0) { throw 'Check the profiles baseline' }
    git apply --index $delta
    if ($LASTEXITCODE -ne 0) { throw 'Personal patch failed' }
}
$expected = git rev-parse --verify "$before^{tree}"
if ($LASTEXITCODE -ne 0) { throw 'Saved tree unavailable' }
$actual = git write-tree
if ($LASTEXITCODE -ne 0 -or $actual -ne $expected) { throw 'Recovered tree differs' }
```

This recovers tracked files only. Preserve local changes separately before starting. Compare the recovered source against the [Windows validation record](validation.md#windows-11-validation-on-20-december-2026) before porting it. Never replay a machine-specific update script on a different build.

For a rewritten source tree, port the decisions by responsibility using the [change register](changes.md), including new entry points, removed features and the independent recovery tool. Document every deviation and repeat the same validation before deployment.
