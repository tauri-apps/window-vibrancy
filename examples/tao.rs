// Copyright 2019-2022 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

fn main() {
    #[cfg(target_os = "windows")]
    use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
    use tao::{
        event::{ElementState, Event, MouseButton, WindowEvent},
        event_loop::{ControlFlow, EventLoop},
        window::WindowBuilder,
    };
    use window_vibrancy::*;

    let event_loop = EventLoop::new();

    #[allow(unused_mut)]
    let mut builder = WindowBuilder::new()
        .with_decorations(false)
        .with_transparent(true);
    #[cfg(target_os = "windows")]
    {
        builder = builder.with_undecorated_shadow(false);
    }
    let window = builder.build(&event_loop).unwrap();

    #[cfg(target_os = "windows")]
    apply_acrylic(&window, None)
        .expect("Unsupported platform! 'apply_blur' is only supported on Windows");

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    apply_wayland_blur(&window, None)
        .expect("Unsupported platform! 'apply_wayland_blur' needs a Wayland compositor with blur");

    #[cfg(target_os = "macos")]
    {
        let options = LiquidGlassOptions::new(NSGlassEffectViewStyle::Clear)
            .radius(26.0)
            .interactive(true);

        apply_liquid_glass(&window, options)
            .expect("Unsupported platform! 'apply_liquid_glass' is only supported on macOS 26+");
    }

    #[cfg(target_os = "windows")]
    window.set_undecorated_shadow(true);
    window.set_title("A fantastic window!");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            Event::WindowEvent {
                event:
                    WindowEvent::MouseInput {
                        state: ElementState::Pressed,
                        button: MouseButton::Left,
                        ..
                    },
                ..
            } => {
                window.drag_window().unwrap();
            }
            _ => (),
        }
    });
}
