//! A story's own time, and the scrubber that moves it.

use rune::tok::{self, radius, type_};
use rune::{Drag, El, el, row, text};

/// The scrubber's reach, in seconds, for a story with no motion span.
const OPEN_SPAN: f64 = 10.0;

/// A story's own time, in seconds since the story started.
///
/// Keep one in the story's state, draw from [`Clock::now`], and name it with
/// [`Story::clock`](crate::Story::clock). The story then advances it on Rune's animation time
/// ([`Tx::t`](rune::Tx::t)), so the playground's own time controls pause it, step it a frame
/// and slow it together with Rune's animations, and shows a scrubber beside the stage to move
/// it by hand. Headless renders step the same time, so `--at 0.8` shows the story 0.8 s in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clock {
    at: f64,
    /// Rune's animation time at the last [`Clock::tick`].
    last: Option<f64>,
}

impl Clock {
    /// A clock at 0.
    pub const fn new() -> Self {
        Self {
            at: 0.0,
            last: None,
        }
    }

    /// Seconds of story time so far: what a view draws from.
    pub fn now(&self) -> f64 {
        self.at
    }

    /// Advances by what Rune's animation time `t` gained since the last call; true when story
    /// time moved. The first call only notes where `t` is.
    pub(crate) fn tick(&mut self, t: f64) -> bool {
        let gained = self.last.map_or(0.0, |last| (t - last).max(0.0));
        self.last = Some(t);
        self.at += gained;
        gained > 0.0
    }

    pub(crate) fn seek(&mut self, seconds: f64) {
        self.at = seconds;
    }
}

/// The scrubber for `clock` in a story's side column, in the playground's own look: a track
/// over `span` seconds and the time.
pub(crate) fn panel<P: 'static>(
    clock: &Clock,
    lens: fn(&mut P) -> &mut Clock,
    span: Option<f64>,
    dark: bool,
) -> El {
    let t = tok::theme(dark);
    let reach = span.unwrap_or_else(|| OPEN_SPAN.max(clock.now()));
    let done = (clock.now() / reach).clamp(0.0, 1.0) as f32;
    let readout = match span {
        Some(span) => format!("{:.2} / {span:.2} s", clock.now()),
        None => format!("{:.2} s", clock.now()),
    };

    // Two parts sharing the width as the time shares the span, the knob between them.
    let scrub = row()
        .key("storybook-clock-scrub")
        .grow(1.0)
        .h(20.0)
        .center_y()
        .role("slider")
        .label("Time")
        .child(
            el().h(4.0)
                .grow(done.max(0.0001))
                .radius(2.0)
                .fill(t.text_secondary),
        )
        .child(
            el().key("storybook-clock-knob")
                .size(12.0, 12.0)
                .radius(6.0)
                .fill(t.text),
        )
        .child(
            el().h(4.0)
                .grow((1.0 - done).max(0.0001))
                .radius(2.0)
                .fill(t.control_off),
        )
        .on_drag(move |p: &mut P, drag: &mut Drag, _| {
            let at = f64::from((drag.x / drag.w.max(1.0)).clamp(0.0, 1.0)) * reach;
            lens(p).seek(at);
        });

    row()
        .key("storybook-clock")
        .w_full()
        .padding(8.0)
        .gap(10.0)
        .center_y()
        .radius(radius::LG)
        .fill(t.card)
        .outline(1.0, 0.0, t.card_border)
        .child(scrub)
        .child(
            text(readout)
                .key("storybook-clock-time")
                .font(type_::MONO_CAPTION)
                .color(t.text_secondary),
        )
}
