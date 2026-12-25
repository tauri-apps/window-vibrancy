# window-vibrancy

[![](https://img.shields.io/crates/v/window-vibrancy)](https://crates.io/crates/window-vibrancy) [![](https://img.shields.io/docsrs/window-vibrancy)](https://docs.rs/window-vibrancy/) ![](https://img.shields.io/crates/l/window-vibrancy)
[![Chat Server](https://img.shields.io/badge/chat-on%20discord-7289da.svg)](https://discord.gg/SpmNs4S)

Make your windows vibrant.

> [!Tip]
> If you're using `tauri@v1`, you need to use version `0.4` of this crate.

## Platform-specific

- **Linux**: Blur on Wayland compositors that support `ext-background-effect-v1` (KDE Plasma 6.8 and newer), through `apply_wayland_blur`. Other effects are controlled by the compositor installed on the end-user system.

## Example

```rs
use window_vibrancy::{apply_blur, apply_vibrancy, NSVisualEffectMaterial};

#[cfg(target_os = "macos")]
apply_vibrancy(&window, NSVisualEffectMaterial::HudWindow, None, None)
    .expect("Unsupported platform! 'apply_vibrancy' is only supported on macOS");

#[cfg(target_os = "windows")]
apply_blur(&window, Some((18, 18, 18, 125)))
    .expect("Unsupported platform! 'apply_blur' is only supported on Windows");

#[cfg(target_os = "linux")]
apply_wayland_blur(&window, None)
    .expect("Unsupported platform! 'apply_wayland_blur' needs a Wayland compositor with blur");
```

### Wayland blur with rounded corners

A page that rounds its corners should only be blurred inside them. Pass the window's logical size and the radius, and pass them again when the window is resized:

```rs
use window_vibrancy::{apply_wayland_blur, RoundedRect};

#[cfg(target_os = "linux")]
apply_wayland_blur(&window, Some(RoundedRect { width: 1000, height: 670, radius: 8 }))
    .expect("Unsupported platform! 'apply_wayland_blur' needs a Wayland compositor with blur");
```

### macOS Liquid Glass Effect (macOS 26+)

For macOS 26 and newer, you can use the new `apply_liquid_glass` function with the modern glass effect:

```rs
use window_vibrancy::{apply_liquid_glass, LiquidGlassOptions, NSGlassEffectViewStyle};

#[cfg(target_os = "macos")]
{
    let options = LiquidGlassOptions::new(NSGlassEffectViewStyle::Clear)
        .radius(26.0)
        .opaque(false)
        // macOS 27+ only, ignored on macOS 26
        .interactive(true);

    apply_liquid_glass(&window, options)
        .expect("Unsupported platform! 'apply_liquid_glass' is only supported on macOS 26+");
}
```

The `.interactive(true)` option enables the glass' visual response to user interactions (`NSGlassEffectView.effectIsInteractive`). It requires macOS 27 or newer and is silently ignored on macOS 26 and older.

**Advanced Usage with WebView:**

If you manage the primary content view yourself (for example a `WKWebView`), you can pass its pointer via the `.content_view()` method so the crate can reparent it into the glass view's `contentView`:

```rs
use window_vibrancy::{apply_liquid_glass, LiquidGlassOptions, NSGlassEffectViewStyle};
use std::ptr::NonNull;

#[cfg(target_os = "macos")]
{
    let webview: NonNull<std::ffi::c_void> = find_webview(&window);

    let options = LiquidGlassOptions::new(NSGlassEffectViewStyle::Clear)
        .radius(26.0)
        .content_view(webview);

    apply_liquid_glass(&window, options)
        .expect("Failed to apply liquid glass");
}
```

For a complete example of WebView integration with Tauri, see [`examples/tauri/src-tauri/src/main.rs`](https://github.com/tauri-apps/window-vibrancy/blob/dev/examples/tauri/src-tauri/src/main.rs).

## Tauri

if you are using tauri, don't forget to:

* set `html, body { background: transparent }` see [index.html#L12](https://github.com/tauri-apps/window-vibrancy/blob/dev/examples/tauri/public/index.html#L12)
* set `"windows": [ { "transparent": true } ]` see [tauri.conf.json#L57](https://github.com/tauri-apps/window-vibrancy/blob/dev/examples/tauri/src-tauri/tauri.conf.json#L57)
* on **macos** set `"macOSPrivateApi": true` see [tauri.conf.json#L49](https://github.com/tauri-apps/window-vibrancy/blob/dev/examples/tauri/src-tauri/tauri.conf.json#L49)

For a more complete example of usage with [tauri](https://tauri.app/), see [`examples/tauri`](https://github.com/tauri-apps/window-vibrancy/tree/dev/examples/tauri).

### Diagnosing Mica on Windows 11

To compare Mica and Acrylic without a webview, run the same native winit example
in separate processes:

```sh
cargo run --example winit
cargo run --example winit -- --mica
```

The first command requests Acrylic; the second requests Mica. Check both while
their window is active; close each with Alt+F4 before starting the next. A
successful library call does not establish which material Windows actually
draws. Mica is opaque and uses the desktop wallpaper and theme; Windows can
display a solid fallback based on focus, transparency
preferences, contrast settings, power state, or available hardware. See
[Microsoft's Mica documentation](https://learn.microsoft.com/en-us/windows/apps/design/style/mica#usability-and-adaptability).
If the native Mica example works but a Tauri window does not, compare the
transparent WebView content and window configuration before attributing the
problem to the backdrop API.

## Available functions

| Function                                  |     Supported platforms      | Notes                                                                                              |
|:------------------------------------------|:----------------------------:|:---------------------------------------------------------------------------------------------------|
| `apply_blur`&`clear_blur`                 | Windows  7/10/11 (22H1 only) | Bad performance when resizing/dragging the window on Windows 11 build 22621+.                      |
| `apply_acrylic`&`clear_acrylic`           |        Windows 10/11         | Bad performance when resizing/dragging the window on Windows 10 v1903+ and Windows 11 build 22000. |
| `apply_mica`&`clear_mica`                 |          Windows 11          |                                                                                                    |
| `apply_vibrancy`&`clear_vibrancy`         |    macOS 10.10 and newer     |                                                                                                    |
| `apply_liquid_glass`&`clear_liquid_glass` |      macOS 26 and newer      | Modern glass effect with customizable radius, tint color, opacity and interactive (macOS 27+) options. |
| `apply_wayland_blur`&`clear_wayland_blur` | Linux, Wayland with `ext-background-effect-v1` | KDE Plasma 6.8 and newer. Optional rounded region for windows with rounded corners. |

## Screenshots

<p align="center">

| apply_blur | apply_acrylic | apply_mica | apply_vibrancy | apply_wayland_blur |
| :---:      | :---:         | :---:      | :---:          | :---:              |
| ![apply_blur screenshot](https://github.com/tauri-apps/window-vibrancy/blob/dev/screenshots/apply_blur.png?raw=true) | ![apply_blur screenshot](https://github.com/tauri-apps/window-vibrancy/blob/dev/screenshots/apply_acrylic.png?raw=true) | ![apply_mica screenshot](https://github.com/tauri-apps/window-vibrancy/blob/dev/screenshots/apply_mica.png?raw=true) | ![apply_vibrancy screenshot](https://github.com/tauri-apps/window-vibrancy/blob/dev/screenshots/apply_vibrancy.png?raw=true) | ![apply_wayland_blur screenshot](screenshots/apply_wayland_blur.png?raw=true) |

</p>
