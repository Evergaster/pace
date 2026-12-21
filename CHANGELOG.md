# Changelog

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
