# Deterministic Office fallback fonts

These fonts are copied from the Google Fonts repository at commit
`2d85e20401920891efb7cd6272d6339685df2820`.

| File | Upstream path | SHA-256 |
| --- | --- | --- |
| `Carlito-Regular.ttf` | `ofl/carlito/Carlito-Regular.ttf` | `f6418f708baede9789daef5d458c0f53d2a888af9820e8062934e504fedc6595` |
| `Carlito-Bold.ttf` | `ofl/carlito/Carlito-Bold.ttf` | `bb5d20f79b82599ec72983597437373a80f2d2085fa91fc144fd74e876a594db` |
| `Carlito-Italic.ttf` | `ofl/carlito/Carlito-Italic.ttf` | `0b019225e58d702bfedcbd35c21696769f8ee115cb6343f84c2f240312450d1c` |
| `Carlito-BoldItalic.ttf` | `ofl/carlito/Carlito-BoldItalic.ttf` | `b32928186c119599e03ca6a1ffc680fdcb7fac95772f4b95d989cf6cd3861517` |
| `NotoSansJP-VariableFont_wght.ttf` | `ofl/notosansjp/NotoSansJP[wght].ttf` | `c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f` |

All files are distributed under the SIL Open Font License 1.1 in `OFL.txt`.

## Export fallback fonts

The `export-fallback/` directory contains the original font files and notices
from the [epaint_default_fonts 0.38.1 archive](https://crates.io/crates/epaint_default_fonts/0.38.1).
The archive SHA-256 is `ce0a6abdf4287d0cf22a9f1e0e7397e1a8cf7ac7210c5161e82db904e7fdafe4`.
The upstream files are in [crates/epaint_default_fonts/fonts](https://github.com/emilk/egui/tree/4c9460b644b27168d16fdadf646f4390aab2250f/crates/epaint_default_fonts/fonts).
The text and SVG renderers register the fonts in the order below.
KDV's Rust code is under MIT. The Cargo package license expression includes
the licenses of the bundled fonts.

| File | SHA-256 | License notice |
| --- | --- | --- |
| `Ubuntu-Light.ttf` | `80307b8da7649aa4ee4d484b232140e3ce1ec0ca093073d3c53c8f5a5ced7a70` | [Ubuntu Font License 1.0](export-fallback/UFL.txt) |
| `Hack-Regular.ttf` | `15f55cc0c85a2988d2b4b3a8cdb5d77fdfbaf319e1bb5309d725db9818fb7125` | [Hack MIT, Bitstream Vera and DejaVu notices](export-fallback/Hack-Regular.txt) |
| `NotoEmoji-Regular.ttf` | `415dc6290378574135b64c808dc640c1df7531973290c4970c51fdeb849cb0c5` | [SIL Open Font License 1.1](export-fallback/OFL.txt) |
| `emoji-icon-font.ttf` | `f426bec371f484646d002717e2c555a95cd5145e635d83a48bbef83f3abf18ca` | [John Slegers, MIT](export-fallback/emoji-icon-font-mit-license.txt) |
