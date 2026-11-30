//! Render the native JSON view headlessly and save PNG screenshots:
//! `cargo run -p pagemd-gpui --example json_capture -- data.json OUT_DIR`
use std::{path::PathBuf, sync::Arc, time::Duration};

use gpui_kit::{
    assets::AllAssets,
    component::{Theme, ThemeMode},
    test::TestWindowExt as _,
    *,
};
use pagemd_gpui::JsonView;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(input), Some(output)) = (args.next(), args.next()) else {
        eprintln!("usage: json_capture <FILE.json> <OUT_DIR>");
        std::process::exit(2);
    };
    let output = PathBuf::from(output);
    std::fs::create_dir_all(&output).unwrap();
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        Arc::new(AllAssets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(gpui_kit::init);
    for (mode, theme) in
        [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")]
    {
        let (handle, view) = cx
            .update(|cx| {
                Theme::change(mode, None, cx);
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(1280.), px(800.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |window, cx| {
                        cx.new(|cx| {
                            let mut view = JsonView::new(window, cx);
                            view.set_title(Some("orders-export.json"), cx);
                            view.load_path(input.clone(), cx);
                            view
                        })
                    },
                )
            })
            .unwrap();
        let shot = |cx: &mut HeadlessAppContext, name: &str| {
            for _ in 0..6 {
                std::thread::sleep(Duration::from_millis(30));
                cx.run_until_parked();
                cx.update_window(handle, |_, window, cx| {
                    window.render_frame(cx)
                })
                .unwrap();
            }
            let path = output.join(format!("json-{name}-{theme}.png"));
            cx.capture_screenshot(handle).unwrap().save(&path).unwrap();
            println!("{}", path.display());
        };
        shot(&mut cx, "loading");
        while cx.update(|cx| view.read(cx).is_loading()) {
            std::thread::sleep(Duration::from_millis(50));
            cx.run_until_parked();
        }
        if let Some(error) = cx.update(|cx| view.read(cx).error()) {
            panic!("{error}");
        }
        shot(&mut cx, "root");
        cx.update(|cx| {
            view.update(cx, |view, cx| {
                view.select_path("$.orders[2].customer", cx);
            })
        });
        shot(&mut cx, "selected");
        cx.update_window(handle, |_, window, cx| {
            view.update(cx, |view, cx| view.search("Customer 7", window, cx))
        })
        .unwrap();
        for _ in 0..200 {
            std::thread::sleep(Duration::from_millis(20));
            cx.run_until_parked();
        }
        shot(&mut cx, "search");
    }
}
