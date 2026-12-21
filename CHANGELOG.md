# Changelog

## 0.2.0

- Added in-app self-update directly from the update notification with one-click update and restart.
- Replaced the update popup with a minimal bottom-center pill with smooth enter, morph, and click-to-dismiss animations.
- Added a live Transparent background toggle and Background opacity slider in Settings (blur controlled by your compositor).
- Hid opaque typing canvas fade strips while Transparent background is enabled.
- Added the Everforest dark theme (15 built-in themes).
- Exposed all non-slider settings, system monospace fonts, UI scale, and update actions in the command palette.
- Adopted a 12-spoke classic radial spinner across update checks and loading states.
- Set the Wayland `app_id` to `pace` so compositor window rules match reliably.
- Eliminated startup layout settling by snapping outer containers and footer geometry on launch.

## 0.1.1

- Added `pace -v`, `version`, `-h`, `--help`, and `help` CLI flags.
- Wrapped typing lines dynamically when extra letters overflow so trailing words never clip.
- Positioned the language badge right above test text without shifting the arena.
- Fixed instant layout updates on Stats, Settings, and Results (including `load more`).
- Filtered short legacy tests (<10 words / <15s) out of Momentum and best WPM stats.
- Added a rotating loader and smooth transitions for update checks, modals, toasts, and PB crown.
- Restrained button press scale, unified toggle switches, and fixed dropdown/overlay exit animations.
- Saved and restored window size and maximized state across restarts.
- Hardened SQLite errors, atomic config saves, scoped personal bests, audio recovery, and WCAG contrast.
- Added accessible roles/labels, hardened the self-updater and desktop install, and tightened font parsing.

## 0.1.0

- First Linux release (Wayland, Vulkan), built in Rust + Rune for zero-lag GPU rendering.
- Fluid smooth caret with subtle motion blur, soft line scroll, and Line, Block, or Underline styles.
- Live system monospace font picker with glyph-width measurement and Knuth-Plass balanced Justify.
- Split borderless mode bar, optional shortcut hints, and focus-mode fade while typing.
- Instant Tab / Ctrl+K command palette and searchable two-column Settings.
- Pure-Rust mechanical switch audio (cpal / PipeWire & ALSA) with two embedded switch packs.
- Bundled SQLite stats: interactive chart, 52-week heatmap, split PBs, practice mode, and CSV export.
- Frameless GTK/Qt-style Linux controls, 14 themes, Auto OS scaling, and pace update CLI.
