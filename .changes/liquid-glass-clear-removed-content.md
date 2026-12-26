---
"window-vibrancy": patch
---

On macOS, fixed a use-after-free in `clear_liquid_glass` when the `content_view` was removed and released after `apply_liquid_glass`. A content view that the app removed or moved out of the glass view is no longer put back into the window.
