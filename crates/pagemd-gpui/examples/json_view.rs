//! Browse a JSON file natively: `cargo run -p pagemd-gpui --example json_view -- data.json`
use gpui_kit::{
    component::{Theme, ThemeMode},
    *,
};
use pagemd_gpui::JsonView;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: json_view <FILE.json> [--dark]");
        std::process::exit(2);
    };
    let dark = args.any(|arg| arg == "--dark");
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1280.), px(800.)),
                cx,
            ))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                Some(window),
                cx,
            );
            let name = std::path::Path::new(&path)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
            cx.new(|cx| {
                let mut view = JsonView::new(window, cx);
                view.set_title(name, cx);
                view.load_path(path.clone(), cx);
                view
            })
        })
        .expect("open the window");
        cx.activate(true);
    });
}
