---
"window-vibrancy": patch
---

On macOS, calling `apply_vibrancy` again on the same window now replaces the previous effect. Before, the new effect was added below the old one, so it was not visible, and `clear_vibrancy` removed only one of them.
