# Symtropy Nexus launcher and settings v0.1

## Purpose

The Nexus launcher is the entry point for the existing multi-experience Bevy application. This change improves its existing UI rather than introducing a bespoke editor or renderer.

## Home page

- Displays experiences from `ExperienceRegistry`.
- Each experience is a pointer-operable card with name, subtitle, readiness state and selected/hovered styling.
- Up/down and number-key navigation remain available.
- Enter and N launch the selected experience.
- Settings and Quit are real actions.
- Empty registries, out-of-range selections and unavailable experiences fail closed instead of indexing or launching invalid entries.

## Settings page

The first settings slice deliberately covers only application/window preferences:

| Setting | Behavior | Default |
|---|---|---|
| Fullscreen | Current-monitor borderless fullscreen / windowed | Off |
| VSync | Bevy automatic VSync / automatic no-VSync | On |
| Reduce motion | Freezes the decorative Nexus background animation | Off |

Mouse actions and keyboard shortcuts are both supported. Settings are saved as human-readable JSON under the user's configuration directory. `XDG_CONFIG_HOME` takes precedence for Linux and isolated test environments; Windows uses `APPDATA`; other platforms currently use `$HOME/.config/symtropy`.

Older settings documents can omit newly added fields because the settings structure uses serde defaults. If settings cannot be read, Nexus falls back to safe defaults. A persistence failure is logged but does not prevent launching an experience.

## Scope boundaries

This is not a game editor, project browser, asset manager, simulation workbench, or renderer replacement. It does not change a project's physics, simulation clock, solver parameters, input profile or scientific settings. Those belong to project/workbench configuration and must not be altered by global launcher preferences.

The existing Bevy renderer remains authoritative. This code is authored against the workspace's current Bevy 0.19 baseline; the separate Bevy 0.20.1 migration/evaluation must port and qualify it as part of that migration rather than being mixed into this branch.

## Verification

The launcher module contains unit tests for:

- Empty registry selection.
- Selection bounds and non-wrapping behavior.
- Settings defaults.
- JSON round-trip.
- Backward-compatible settings documents with omitted fields.

CI runs `cargo test -p symtropy-launcher --lib` on Ubuntu, Windows and macOS, in addition to the existing formatting, Clippy, core-physics tests and workspace check.

No claim is made about visual/browser acceptance or runtime window behavior until the exact PR head passes CI and the application is exercised on supported desktop platforms.
