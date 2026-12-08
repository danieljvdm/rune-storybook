//! A storybook of two stories on a bare Rune app.
//!
//! ```text
//! cargo run --example gallery                                  the app; ⌘⇧D opens the storybook
//! cargo run --example gallery -- --playground Status/Pulse     the storybook, open on a story
//! cargo run --example gallery -- --export out                  out/index.html and its pictures
//! ```

use rune::tok::{self, radius, type_};
use rune::{App, AppSpec, Color, Cx, El, col, el, row, text};
use rune_storybook::{Clock, Export, Story, Storybook};

/// The app has nothing of its own to show: the stories are the point.
struct Demo;

fn demo(_: &Demo, cx: &mut Cx<Demo>) -> El {
    let t = tok::theme(cx.system_dark());
    col().w_full().h_full().center().fill(t.bg).child(
        text("⌘⇧D opens the storybook")
            .font(type_::BODY)
            .color(t.text_secondary),
    )
}

/// A story's state is its arguments.
#[derive(Default)]
struct Buttons {
    disabled: bool,
}

fn buttons(b: &Buttons, cx: &mut Cx<Buttons>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let button = |label: &'static str, fill: Color, ink: Color| {
        row()
            .key(label)
            .h(32.0)
            .px(14.0)
            .center_y()
            .radius(radius::SM)
            .fill(fill)
            .opacity(if b.disabled { 0.4 } else { 1.0 })
            .child(text(label).font(type_::TITLE).color(ink))
    };
    // The stage says which appearance it is in; the story paints its own background.
    row()
        .padding(24.0)
        .gap(12.0)
        .fill(t.bg)
        .child(button("Save", tok::accent(0, dark), Color::WHITE))
        .child(button("Cancel", t.control_track, t.text))
}

struct Pulse {
    clock: Clock,
}

fn pulse(p: &Pulse, cx: &mut Cx<Pulse>) -> El {
    let dark = cx.system_dark();
    // Drawn from the story's clock, so the panel's scrubber moves it and the export can
    // photograph it at any time.
    let turn = p.clock.now() / SPAN * std::f64::consts::TAU;
    row()
        .padding(24.0)
        .gap(8.0)
        .fill(tok::theme(dark).bg)
        .children((0..5).map(|i| {
            let lit = 0.5 + 0.5 * (turn - f64::from(i) * 0.7).sin();
            el().key(format!("dot-{i}"))
                .size(10.0, 10.0)
                .radius(5.0)
                .fill(tok::accent(0, dark))
                .opacity(0.15 + 0.85 * lit as f32)
        }))
}

/// One turn of the pulse, in seconds.
const SPAN: f64 = 1.6;

/// Built the same way for the window and for the export, so both have the same stories.
fn book() -> Storybook<Demo> {
    Storybook::new()
        .story(
            Story::new("Controls/Button", Buttons::default, buttons)
                .variant("Enabled", |b| b.disabled = false)
                .variant("Disabled", |b| b.disabled = true),
        )
        .story(
            Story::new(
                "Status/Pulse",
                || Pulse {
                    clock: Clock::new(),
                },
                pulse,
            )
            .clock(|p| &p.clock, |p| &mut p.clock)
            .motion(SPAN, 8),
        )
}

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--export") {
        let out = args.next().unwrap_or_else(|| "storybook".to_owned());
        // Each picture is this program again, with Rune's headless flags.
        let program = std::env::current_exe().expect("the path of this program");
        let report = Export::new(program, out)
            .title("Gallery")
            .run(book().stories())
            .expect("a folder to write the page into");
        for failure in &report.failures {
            eprintln!("{}: {}", failure.picture, failure.reason);
        }
        println!("{}", report.index.display());
        return;
    }
    // Rune reads its own flags (`--playground`, `--snap`, ...) from the command line.
    let spec = AppSpec::new("Gallery", (900.0, 600.0), || Demo, demo);
    App::new(spec).playground(book().into_playground()).run();
}
