# Credits & Third-Party Acknowledgements

Pace builds upon wonderful open-source projects, datasets, and community assets. This document provides attribution and license details for third-party resources used in Pace.

## Monkeytype

- **Project:** [Monkeytype](https://monkeytype.com)
- **Repository:** [github.com/monkeytypegame/monkeytype](https://github.com/monkeytypegame/monkeytype)
- **Author / Maintainers:** MiKi and the Monkeytype community
- **License:** [GNU General Public License v3.0 (GPL-3.0)](https://github.com/monkeytypegame/monkeytype/blob/master/LICENSE)

Assets and logic derived from Monkeytype:

1. **Mechanical Switch Audio Samples:**
   - NovelKeys Cream keypress audio profiles (`assets/sounds/nk_creams/`)
   - Akko Lavender Purple keypress audio profiles (`assets/sounds/akko_lavenders/`)
2. **Wordlist Dictionaries:**
   - `english_200.txt`, `english_1k.txt`, `english_5k.txt`, and `english_10k.txt` (`assets/words/`)
3. **Calculation Formulas:**
   - Net WPM (correct word credit + trailing space)
   - Keystroke-based non-penalizing accuracy model
   - Consistency rating using the Kogasa sigmoid algorithm applied to 1-second burst distributions

## Lucide Icons

- **Project:** [Lucide](https://lucide.dev)
- **Repository:** [github.com/lucide-icons/lucide](https://github.com/lucide-icons/lucide)
- **License:** [ISC License](https://github.com/lucide-icons/lucide/blob/main/LICENSE)
- **Used for:** Symbolic stroke icons across the Mode Bar, Command Palette, Results, and Settings views.

## Core Libraries & Tooling

- **Rune:** [anomalyco/rune](https://github.com/anomalyco/rune) — GPU-accelerated native Rust UI runtime.
- **SQLite3 / rusqlite:** D. Richard Hipp / SQLite Consortium (Public Domain) and rusqlite contributors (MIT).
