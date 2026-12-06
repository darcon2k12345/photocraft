# craft-update (vendored)

A copy of `crates/update` from https://github.com/storytold/craft-libs at commit
`683fe06031224725b913c8ad3697d8e8bfec6c90` (MIT OR Apache-2.0; see LICENSE-MIT, LICENSE-APACHE and NOTICE here). It replaces the git
copy through `[patch."https://github.com/storytold/craft-libs"]` in the root Cargo.toml, so the
`craft` crate's re-export (`craft::update`) uses it too. The manifest was made standalone
(workspace-inherited fields written out; the sibling craft crates it needs are git dependencies at the
same commit; the custom test harness and the dev-dependencies were left out, so this copy's own unit
tests do not run here). Four behavioural changes:

- `src/detect.rs`: a Windows Installer entry counts as ours when its publisher is `Patronus` (as well
  as the previous publisher, `Learning Machines LLC`, so installs made before the rename are still
  found and upgraded). Upstream only accepts `Learning Machines LLC`.
- `src/msi_migrate.rs`: the suite folder under Programs is `Patronus` rather than `ArtCraft`.
- `src/detect/windows.rs` (and `src/detect.rs`): finding a Windows install. Upstream looked for the install folder
  (`Software\<App>\InstallDir`) and the exe (`App Paths`) only under `HKEY_LOCAL_MACHINE`, but an
  install for one account is registered under `HKEY_CURRENT_USER`, so it was reported as installed with
  no program file (the location became the app's bare name and "Open" failed). Now both hives are read,
  the package's own `Craft.<id>` uninstall entry is used when Windows' entry has no `InstallLocation`,
  and the per-user default folders (`%LOCALAPPDATA%\\Programs\\Patronus\\<App>`, then `Programs\\<App>`)
  are searched as a last resort.
- `src/msi_migrate.rs`: `MOVE_PER_USER_TO_EVERYONE` is `false`, so updating a per-user copy keeps it a
  per-user copy instead of turning it into an install for everyone under Program Files (a UAC prompt and
  a removed old copy). The planner itself is unchanged and still tested with the move switched on.

To move to a newer craft-libs revision, copy `crates/update` again and re-apply those changes.
