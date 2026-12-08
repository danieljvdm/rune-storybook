//! Stories for a Rune app, declared once and used three ways: in the window, as stills, and
//! as a static web page.
//!
//! Rune already has the gallery: [`App::playground`](rune::App::playground) lists stories by
//! group, shows one on a stage in light or dark, and renders it headless with
//! `--playground NAME --variant V --snap out.png`. This crate adds what a design system needs
//! on top of it and nothing else:
//!
//! - [`Story`]: a playground story that also says how to photograph it, with a still per
//!   variant and, for motion, frames over a span of time.
//! - [`Clock`]: a story's own time. The playground's time controls pause it, step it and slow
//!   it, and a scrubber beside the stage moves it by hand, so an animation can be stopped on
//!   any frame.
//! - [`Export`]: renders every story, variant and appearance through the app's own headless
//!   path, one process a picture, and writes `index.html` over the pictures.
//!
//! ```no_run
//! use rune::{App, AppSpec, Cx, El, el, text};
//! use rune_storybook::{Clock, Export, Story, Storybook};
//!
//! struct Badge { clock: Clock, count: u32 }
//!
//! fn badge(b: &Badge, _: &mut Cx<Badge>) -> El {
//!     // Drawn from the story's clock, so the scrubber moves it.
//!     let pulse = (b.clock.now() * 2.0).sin().abs() as f32;
//!     el().padding(8.0).layer_opacity(0.4 + 0.6 * pulse).child(text(b.count.to_string()))
//! }
//!
//! fn book<S: 'static>() -> Storybook<S> {
//!     Storybook::new().story(
//!         Story::new("Status/Badge", || Badge { clock: Clock::new(), count: 3 }, badge)
//!             .variant("Few", |b| b.count = 3)
//!             .variant("Many", |b| b.count = 128)
//!             .clock(|b| &b.clock, |b| &mut b.clock)
//!             .motion(1.6, 8),
//!     )
//! }
//!
//! # struct State;
//! # fn view(_: &State, _: &mut Cx<State>) -> El { el() }
//! # let spec = AppSpec::new("App", (800.0, 600.0), || State, view);
//! // In the window: ⌘⇧D, or `--playground` at launch.
//! let app = App::new(spec).playground(book::<State>().into_playground());
//!
//! // As a web page: each picture is `this-app --playground PATH --variant V --snap ...`.
//! let report = Export::new(std::env::current_exe().unwrap(), "storybook")
//!     .title("My app")
//!     .run(book::<State>().stories())
//!     .unwrap();
//! println!("{}", report.index.display());
//! # let _ = app;
//! ```
//!
//! # What the app provides
//!
//! - **A headless entry.** [`Export`] starts the program it is given with Rune's flags, so
//!   that program must hand them to an [`App`](rune::App) whose playground is this storybook's
//!   ([`Export::arg`] adds whatever comes before them, such as `--`). Debug builds take the
//!   flags; a release build needs Rune's `tooling` feature.
//! - **Its theme.** A story's view reads the stage's appearance from
//!   [`Cx::system_dark`](rune::Cx::system_dark) and paints its own background.
//! - **Its compositor's eye, if it has one.** A [`Compositor`](rune::Compositor) draws from
//!   the window's state and appearance. While a story shows, the ones to draw from are the
//!   stage's: [`Runtime::playground_state`](rune::Runtime::playground_state) and
//!   [`Runtime::playground_env`](rune::Runtime::playground_env).
//! - **A GPU.** Each picture is a real render.
//!
//! # Limits
//!
//! - The scrubber moves what a view draws from [`Clock::now`]. Rune's own animations (springs,
//!   transitions, loops) pause, step and slow with the clock, but can't be scrubbed.
//! - A [`Story`] takes variants, a poll, a clock and a stage. The rest of a
//!   [`rune::Story`] (its side controls, triggers and overlay frame) isn't passed through.
//! - Pictures are light and dark at 2 device pixels a point, each from its own process, up to
//!   8 at once.
//! - A story on the default [`Stage::Center`](rune::Stage::Center) is cropped to its content.
//!   A [`Stage::Scroll`](rune::Stage::Scroll) or [`Stage::Fill`](rune::Stage::Fill) story is
//!   photographed as the stage shows it: set [`Story::size`] to make the stage large enough.
//! - Motion is a loop of stills, not a video, and needs no encoder.

mod clock;
mod export;
mod html;
mod story;

pub use clock::Clock;
pub use export::{Export, ExportError, Failure, Report};
pub use story::{Motion, Story, StoryInfo, Storybook};
