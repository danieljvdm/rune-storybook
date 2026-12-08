//! A story's own time, and the panel that pauses, scrubs and slows it.

use rune::tok::{self, radius, type_};
use rune::{Color, Drag, El, Icon, col, el, icon, row, spacer, text};

/// The speeds the panel offers.
const RATES: [(f32, &str, &str); 4] = [
    (1.0, "1×", "1"),
    (0.5, "½×", "half"),
    (0.25, "¼×", "quarter"),
    (0.1, "⅒×", "tenth"),
];

/// The scrubber's reach, in seconds, for a story with no motion span.
const OPEN_SPAN: f64 = 10.0;

/// A story's own time, in seconds since the story started.
///
/// Keep one in the story's state, draw from [`Clock::now`], and name it with
/// [`Story::clock`](crate::Story::clock): the story then advances it on the window's logical
/// clock and shows a panel beside the stage to pause it, scrub it and slow it down. Headless
/// renders step the same logical clock, so `--at 0.8` shows the story 0.8 s in.
///
/// A new clock is playing at full speed, at 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Clock {
    at: f64,
    rate: f32,
    playing: bool,
    /// The window's clock at the last [`Clock::tick`].
    last: Option<f64>,
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock {
    pub const fn new() -> Self {
        Self {
            at: 0.0,
            rate: 1.0,
            playing: true,
            last: None,
        }
    }

    /// Seconds of story time so far: what a view draws from.
    pub fn now(&self) -> f64 {
        self.at
    }

    /// How fast story time runs against the window's: 1 at full speed.
    pub fn rate(&self) -> f32 {
        self.rate
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    /// The factor for [`El::time_scale`]: the rate while playing, 0 while paused. A
    /// [`Story::clock`](crate::Story::clock) story's view already runs under it.
    pub fn time_scale(&self) -> f32 {
        if self.playing { self.rate } else { 0.0 }
    }

    /// Advances to the window's logical clock `window` (a poll's `clock`, or
    /// [`Tx::clock`](rune::Tx::clock)); true when story time moved. The first call only
    /// notes where the window's clock is. [`Story::clock`](crate::Story::clock) calls this
    /// every frame; call it yourself only for a clock outside one.
    pub fn tick(&mut self, window: f64) -> bool {
        let elapsed = self.last.map_or(0.0, |last| (window - last).max(0.0));
        self.last = Some(window);
        if !self.playing || elapsed == 0.0 {
            return false;
        }
        self.at += elapsed * f64::from(self.rate);
        true
    }

    pub fn play(&mut self) {
        self.playing = true;
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    /// Sets the rate; anything not finite or below zero is full speed.
    pub fn set_rate(&mut self, rate: f32) {
        self.rate = if rate.is_finite() && rate >= 0.0 {
            rate
        } else {
            1.0
        };
    }

    /// Moves story time to `seconds`, playing or paused.
    pub fn seek(&mut self, seconds: f64) {
        self.at = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
    }
}

static PLAY: Icon = Icon {
    name: "storybook-play",
    view: 16.0,
    body: r#"<path d="M5 3.5L12.5 8L5 12.5V3.5Z" fill="currentColor"/>"#,
};

static PAUSE: Icon = Icon {
    name: "storybook-pause",
    view: 16.0,
    body: r#"<rect x="4.25" y="3.5" width="2.5" height="9" fill="currentColor"/><rect x="9.25" y="3.5" width="2.5" height="9" fill="currentColor"/>"#,
};

static RESTART: Icon = Icon {
    name: "storybook-restart",
    view: 16.0,
    body: r#"<path d="M3.5 8A4.5 4.5 0 1 0 5 4.65M3.25 2.5V5H5.75" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// The panel for `clock` in a story's side column, in the playground's own look: play or
/// pause, back to the start, the time, a scrubber over `span` seconds and the speeds.
pub(crate) fn panel<P: 'static>(
    clock: &Clock,
    lens: fn(&mut P) -> &mut Clock,
    span: Option<f64>,
    dark: bool,
) -> El {
    let t = tok::theme(dark);
    let reach = span.unwrap_or_else(|| OPEN_SPAN.max(clock.now()));
    let done = (clock.now() / reach).clamp(0.0, 1.0) as f32;
    let playing = clock.playing();

    let button = |key: &str, glyph: &'static Icon, label: &str| {
        row()
            .key(key.to_owned())
            .size(24.0, 24.0)
            .center()
            .radius(radius::SM)
            .hover(t.hover)
            .press(t.press)
            .focusable(true)
            .role("button")
            .label(label.to_owned())
            .help(label.to_owned())
            .child(icon(glyph, 16.0).color(t.text))
    };
    let toggle = if playing {
        button("storybook-clock-pause", &PAUSE, "Pause")
    } else {
        button("storybook-clock-play", &PLAY, "Play")
    }
    .on_press(move |p: &mut P| {
        let clock = lens(p);
        if clock.playing() {
            clock.pause();
        } else {
            clock.play();
        }
    });
    let restart = button("storybook-clock-restart", &RESTART, "Back to the start")
        .on_press(move |p: &mut P| lens(p).seek(0.0));
    let readout = match span {
        Some(span) => format!("{:.2} / {span:.2} s", clock.now()),
        None => format!("{:.2} s", clock.now()),
    };
    let transport = row()
        .w_full()
        .gap(4.0)
        .center_y()
        .child(toggle)
        .child(restart)
        .child(spacer())
        .child(
            text(readout)
                .key("storybook-clock-time")
                .font(type_::MONO_CAPTION)
                .color(t.text_secondary),
        );

    // Two parts sharing the width as the time shares the span, the knob between them.
    let scrub = row()
        .key("storybook-clock-scrub")
        .w_full()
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

    let rates = row()
        .w_full()
        .gap(2.0)
        .children(RATES.map(|(rate, name, key)| {
            let on = (clock.rate() - rate).abs() < f32::EPSILON;
            row()
                .key(format!("storybook-clock-rate-{key}"))
                .grow(1.0)
                .h(24.0)
                .center()
                .radius(radius::SM)
                .fill(if on {
                    t.control_off
                } else {
                    Color::TRANSPARENT
                })
                .hover(if on { t.control_off } else { t.hover })
                .press(t.press)
                .focusable(true)
                .role("button")
                .label(format!("{name} speed"))
                .child(text(name).font(type_::LABEL).color(if on {
                    t.text
                } else {
                    t.text_secondary
                }))
                .on_press(move |p: &mut P| lens(p).set_rate(rate))
        }));

    col()
        .key("storybook-clock")
        .w_full()
        .padding(8.0)
        .gap(6.0)
        .radius(radius::LG)
        .fill(t.card)
        .outline(1.0, 0.0, t.card_border)
        .child(transport)
        .child(scrub)
        .child(rates)
}
