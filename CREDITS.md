# Credits & Third-Party Acknowledgements

Pace builds upon open-source projects, datasets, and community assets. This document provides attribution and license details for third-party resources used in Pace.

## Monkeytype

- **Project:** [Monkeytype](https://monkeytype.com)
- **Repository:** [github.com/monkeytypegame/monkeytype](https://github.com/monkeytypegame/monkeytype)
- **Author / Maintainers:** MiKi and the Monkeytype community
- **License:** [GNU General Public License v3.0 (GPL-3.0)](https://github.com/monkeytypegame/monkeytype/blob/master/LICENSE)

Assets, formulas, and design inspiration from Monkeytype:

1. **Mechanical Switch & Keypress Audio Samples:**
   - NovelKeys Cream keypress audio profiles (`assets/sounds/nk_creams/`)
   - Akko Lavender Purple keypress audio profiles (`assets/sounds/akko_lavenders/`)
   - Rubber Keys keypress audio profiles (`assets/sounds/rubber_keys/`)
2. **Wordlist Dictionaries:**
   - `english_200.txt`, `english_1k.txt`, `english_5k.txt`, and `english_10k.txt` (`assets/words/`)
   - `spanish_200.txt`, `spanish_1k.txt`, `spanish_5k.txt`, and `spanish_10k.txt` (`assets/words/`) — derived from Monkeytype's `spanish.json`, `spanish_1k.json`, and `spanish_10k.json` word lists (the 5k file is the top 5,000 entries of the 10k list)
3. **Calculation Formulas:**
   - Net WPM (correct word credit + trailing space)
   - Keystroke-based non-penalizing accuracy model
   - Consistency rating using the Kogasa sigmoid algorithm applied to 1-second burst distributions
4. **UI & Theme Inspiration:**
   - Split mode bar, stacked keytips, themed footer, results summary, and color theme palettes.

## Lucide Icons

- **Project:** [Lucide](https://lucide.dev)
- **Repository:** [github.com/lucide-icons/lucide](https://github.com/lucide-icons/lucide)
- **License:** [ISC License](https://github.com/lucide-icons/lucide/blob/main/LICENSE)
- **Used for:** Uniform `24×24` stroke icons rendered natively via `rune::Icon`.

## Core Libraries

- **Rune:** [anomalyco/rune](https://github.com/anomalyco/rune): GPU-accelerated native Rust UI runtime.
- **SQLite3 / rusqlite:** D. Richard Hipp / SQLite Consortium (Public Domain) and rusqlite contributors (MIT).
- **cpal:** RustAudio contributors (Apache-2.0): cross-platform audio output.
