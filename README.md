# rune-storybook

Stories for a [Rune](https://github.com/anomalyco/rune) app, declared once and used three ways: in the window, as stills, and as a static web page.

Rune already has the gallery. `App::playground` lists stories by group, shows one on a stage in light or dark, and renders it headless with `--playground NAME --snap out.png`. This crate adds what a design system needs on top of that:

- `Story`: a playground story that also says how to photograph it, with a still per variant and, for motion, frames over a span of time.
- `Clock`: a story's own time. The playground's time controls pause it, step it and slow it, and a scrubber beside the stage moves it by hand.
- `Export`: renders every story, variant and appearance through the app's own headless path, and writes an `index.html` over the pictures.

![The storybook in the app's window, with a story's scrubber beside the stage](docs/gallery.png)

![The exported page](docs/export.png)

## Use

```toml
[dependencies]
rune-storybook = { git = "https://github.com/danieljvdm/rune-storybook", rev = "..." }
```

Pick a commit of this crate whose Rune `rev`, in its [`Cargo.toml`](Cargo.toml), is the one your app builds with. Cargo treats two revisions of Rune as two crates, and a `Playground` from one does not fit an `App` from the other. `main` follows Rune's `dev`; `git log -S <your Rune rev> -- Cargo.toml` finds the commit for an earlier one.

It is not on crates.io, because Rune is not: a published crate can't depend on a git revision.

```rust
fn book() -> Storybook<Demo> {
    Storybook::new()
        .story(
            Story::new("Controls/Button", Buttons::default, buttons)
                .variant("Enabled", |b| b.disabled = false)
                .variant("Disabled", |b| b.disabled = true),
        )
        .story(
            Story::new("Status/Pulse", || Pulse { clock: Clock::new() }, pulse)
                .clock(|p| &p.clock, |p| &mut p.clock) // a scrubber beside the stage
                .motion(1.6, 8),                       // exported as 8 frames over 1.6 s
        )
}

// In the window: ⌘⇧D, or `--playground` at launch.
App::new(spec).playground(book().into_playground()).run();

// As a web page: each picture is this program again, with Rune's headless flags.
Export::new(std::env::current_exe()?, "storybook").run(book().stories())?;
```

[`examples/gallery.rs`](examples/gallery.rs) is all of it in one file:

```sh
cargo run --example gallery                               # the app; ⌘⇧D opens the storybook
cargo run --example gallery -- --playground Status/Pulse  # the storybook, open on a story
cargo run --example gallery -- --export out               # out/index.html and its pictures
```

The exported folder is self-contained: open it from disk, zip it or serve it as it is.

## What the app provides

- **A headless entry.** `Export` starts the program it is given with Rune's flags, so that program must hand them to an `App` whose playground is this storybook's. `Export::arg` adds whatever the program wants before them. Debug builds take the flags; a release build needs Rune's `tooling` feature.
- **Its theme.** A story's view reads the stage's appearance from `Cx::system_dark` and paints its own background.
- **A GPU.** Each picture is a real render.

## Limits

- The scrubber moves what a view draws from `Clock::now`. Rune's own animations (springs, transitions, loops) pause, step and slow with the clock, but can't be scrubbed.
- A `Story` takes variants, a poll, a clock and a stage. The rest of a `rune::Story` (its side controls, triggers and overlay frame) isn't passed through.
- Pictures are light and dark at 2 device pixels a point. Each is its own process, up to eight at once, so one that crashes costs only itself and an export's time grows with its picture count.
- Motion is a loop of stills, not a video.

The crate's own documentation (`cargo doc --open`) has the rest.

## License

[MIT](LICENSE)
