//! [`Story`], a playground story that knows how to be photographed, and [`Storybook`], the
//! table of them.

use std::time::Duration;

use rune::{Cx, El, Playground, Stage, Tx, col, el};

use crate::clock::{self, Clock};

/// The key of the box a centred story is drawn in, which its stills are cropped to.
pub(crate) const SHOT: &str = "storybook-shot";

type Init<P> = Box<dyn Fn() -> P>;
type View<P> = Box<dyn Fn(&P, &mut Cx<P>) -> El>;
type Apply<P> = Box<dyn Fn(&mut P)>;
type Poll<P> = Box<dyn Fn(&mut P, f64, &mut Tx) -> bool>;

/// Where a story keeps its [`Clock`].
struct ClockAt<P> {
    get: fn(&P) -> &Clock,
    get_mut: fn(&mut P) -> &mut Clock,
}

impl<P> Clone for ClockAt<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for ClockAt<P> {}

/// A story's motion: `frames` stills spread evenly over `seconds`, from 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub seconds: f64,
    pub frames: usize,
}

/// What [`Export`](crate::Export) needs to photograph a story.
#[derive(Clone, Debug, PartialEq)]
pub struct StoryInfo {
    /// Its `"Group/Name"` path, which `--playground` takes.
    pub path: &'static str,
    /// Its variants' names, in order. Empty for a story with none.
    pub variants: Vec<&'static str>,
    pub motion: Option<Motion>,
    /// The stage to photograph it on, in points, from [`Story::size`].
    pub size: Option<(f32, f32)>,
    /// Whether its stills are cropped to its content: true on [`Stage::Center`].
    pub cropped: bool,
}

/// One piece of a design system in one arrangement: a [`rune::Story`] with the state `P`
/// (its arguments), named variants of that state, and how to photograph it.
///
/// ```
/// # use rune::{Cx, El, el};
/// # use rune_storybook::Story;
/// #[derive(Default)]
/// struct Button { label: &'static str, disabled: bool }
/// # fn button(_: &Button, _: &mut Cx<Button>) -> El { el() }
///
/// # let _ =
/// Story::new("Controls/Button", Button::default, button)
///     .variant("Default", |b| b.label = "Send")
///     .variant("Disabled", |b| b.disabled = true)
/// # ;
/// ```
///
/// The path groups it in the playground's list and in the export: everything before the last
/// `/` is its group. Handlers in the view act on `P`, as in any Rune story.
pub struct Story<P: 'static> {
    path: &'static str,
    init: Init<P>,
    view: View<P>,
    variants: Vec<(&'static str, Apply<P>)>,
    poll: Option<Poll<P>>,
    clock: Option<ClockAt<P>>,
    motion: Option<Motion>,
    stage: Stage,
    size: Option<(f32, f32)>,
}

impl<P: 'static> Story<P> {
    /// A story at `path` whose state `init` makes and `view` draws.
    pub fn new(
        path: &'static str,
        init: impl Fn() -> P + 'static,
        view: impl Fn(&P, &mut Cx<P>) -> El + 'static,
    ) -> Self {
        Self {
            path,
            init: Box::new(init),
            view: Box::new(view),
            variants: Vec::new(),
            poll: None,
            clock: None,
            motion: None,
            stage: Stage::Center,
            size: None,
        }
    }

    /// A named variant: `apply` runs on a new state after `init`. The playground lists
    /// variants beside the stage (keys 1 to 9), and the export has a still of each. A story
    /// with variants opens on its first.
    pub fn variant(mut self, name: &'static str, apply: impl Fn(&mut P) + 'static) -> Self {
        self.variants.push((name, Box::new(apply)));
        self
    }

    /// Called every frame while the story shows, after its clock has advanced: true when it
    /// changed the state.
    pub fn poll(mut self, poll: impl Fn(&mut P, f64, &mut Tx) -> bool + 'static) -> Self {
        self.poll = Some(Box::new(poll));
        self
    }

    /// Where the state keeps its [`Clock`]: `.clock(|p| &p.clock, |p| &mut p.clock)`.
    ///
    /// The story then advances that clock every frame on Rune's animation time, so the
    /// playground's time controls pause, step and slow it, and shows its scrubber in the side
    /// column. With [`Story::motion`], story time loops over the motion's span.
    pub fn clock(mut self, get: fn(&P) -> &Clock, get_mut: fn(&mut P) -> &mut Clock) -> Self {
        self.clock = Some(ClockAt { get, get_mut });
        self
    }

    /// Photographs the story as `frames` stills spread over its first `seconds`, instead of
    /// one still at 0. The export plays them as a loop that can be scrubbed.
    pub fn motion(mut self, seconds: f64, frames: usize) -> Self {
        assert!(
            seconds > 0.0 && frames > 0,
            "Story::motion({seconds}, {frames}) for {:?}: both must be above 0",
            self.path
        );
        self.motion = Some(Motion { seconds, frames });
        self
    }

    /// How the stage lays the story out. On [`Stage::Center`], the default, the story takes
    /// the size of its content, in the stage's middle, and its stills are cropped to it. On
    /// [`Stage::Scroll`] and [`Stage::Fill`] the view gets the stage, and its stills are the
    /// stage.
    pub fn stage(mut self, stage: Stage) -> Self {
        self.stage = stage;
        self
    }

    /// The stage to photograph the story on, in points: for a page that needs more room than
    /// the app's window gives its stage, so that all of it shows. Without it a centred story
    /// gets a stage of 1600 × 1200 and the others the stage of the app's own headless window.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Some((width, height));
        self
    }

    fn build(self) -> (rune::Story<P>, StoryInfo) {
        let Self {
            path,
            init,
            view,
            variants,
            poll,
            clock,
            motion,
            stage,
            size,
        } = self;
        let centred = stage == Stage::Center;
        let info = StoryInfo {
            path,
            variants: variants.iter().map(|(name, _)| *name).collect(),
            motion,
            size,
            cropped: centred,
        };
        let span = motion.map(|motion| motion.seconds);

        let mut story = rune::Story::new(path, init, move |p: &P, cx: &mut Cx<P>| {
            let root = view(p, cx);
            if centred {
                col()
                    .w_full()
                    .h_full()
                    .center()
                    .child(el().key(SHOT).child(root))
            } else {
                root
            }
        })
        .stage(stage);
        for (name, apply) in variants {
            story = story.variant(name, apply);
        }
        if let Some(at) = clock {
            story = story.side(move |p: &P, cx: &mut Cx<P>| {
                clock::panel((at.get)(p), at.get_mut, span, cx.system_dark())
            });
        }
        if clock.is_some() || poll.is_some() {
            story = story.poll(move |p: &mut P, window: f64, tx: &mut Tx| {
                let mut changed = false;
                if let Some(at) = clock {
                    let clock = (at.get_mut)(p);
                    changed |= clock.tick(tx.t());
                    if let Some(span) = span
                        && clock.now() >= span
                    {
                        clock.seek(clock.now() % span);
                    }
                    // Paused too: only a later poll can see Rune's time move again.
                    tx.wake_after(Duration::ZERO);
                }
                if let Some(poll) = &poll {
                    changed |= poll(p, window, tx);
                }
                changed
            });
        }
        (story, info)
    }
}

/// A design system's stories: one table that makes the app's [`Playground`] and tells
/// [`Export`](crate::Export) what to photograph. `S` is the app's state, as in
/// `Playground<S>`.
///
/// Build it the same way wherever it is used, so the export photographs the stories the
/// playground has.
pub struct Storybook<S: 'static> {
    playground: Playground<S>,
    stories: Vec<StoryInfo>,
}

impl<S: 'static> Default for Storybook<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: 'static> Storybook<S> {
    /// No stories, on a [`Playground::new`]: in debug builds only, behind ⌘⇧D.
    pub fn new() -> Self {
        Self {
            playground: Playground::new(),
            stories: Vec::new(),
        }
    }

    /// Adds `story`. Panics when an earlier story has the same path or one that makes the
    /// same [`slug`](rune::playground::slug): stills are named by it.
    pub fn story<P: 'static>(mut self, story: Story<P>) -> Self {
        let (story, info) = story.build();
        let slug = rune::playground::slug(info.path);
        if let Some(taken) = self
            .stories
            .iter()
            .find(|other| rune::playground::slug(other.path) == slug)
        {
            panic!(
                "stories {:?} and {:?} would share the stills named {slug:?}",
                taken.path, info.path
            );
        }
        self.playground = self.playground.story(story);
        self.stories.push(info);
        self
    }

    /// Changes the playground itself: its bar, sizes, folds, group order, which of the app's
    /// scenes it lists.
    pub fn playground(mut self, f: impl FnOnce(Playground<S>) -> Playground<S>) -> Self {
        self.playground = f(self.playground);
        self
    }

    /// What [`Export::run`](crate::Export::run) photographs, in the order added.
    pub fn stories(&self) -> &[StoryInfo] {
        &self.stories
    }

    /// The playground for [`App::playground`](rune::App::playground).
    pub fn into_playground(self) -> Playground<S> {
        self.playground
    }
}
