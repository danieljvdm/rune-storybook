//! [`Export`]: every story photographed through the app's own headless path, and the page
//! over the pictures.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use rune::playground::slug;

use crate::html::{self, Cell, Entry, Frame, Group, Page, Picture};
use crate::story::{SHOT, StoryInfo};

/// The folder beside `index.html` that holds the pictures.
const PICTURES: &str = "pictures";

/// What the playground's list and side columns take from a headless window's width, in
/// points: Rune sizes the window, and a story asks for a stage.
const COLUMNS: f32 = 466.0;

/// The stage a centred story is photographed on when it names none: room enough that the
/// crop to its content is all of it.
const ROOM: (f32, f32) = (1600.0, 1200.0);

/// Light or dark, as Rune's `--theme` takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

impl Appearance {
    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// A folder or file the export couldn't write.
#[derive(Debug)]
pub struct ExportError {
    pub path: PathBuf,
    pub source: std::io::Error,
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.source)
    }
}

impl std::error::Error for ExportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// A picture that didn't render. The page shows the reason in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// Which picture: `Controls/Button › Disabled, dark`.
    pub picture: String,
    /// The end of what the render wrote to stderr, or how it ended.
    pub reason: String,
}

/// What an export made.
#[derive(Debug)]
pub struct Report {
    /// The page: `<out>/index.html`.
    pub index: PathBuf,
    /// Pictures rendered.
    pub pictures: usize,
    /// Pictures that didn't render. The export still writes the page.
    pub failures: Vec<Failure>,
}

type Progress = Box<dyn Fn(usize, usize) + Send + Sync>;

/// Renders a storybook to a folder: a PNG for every story, variant and appearance, and an
/// `index.html` that groups them as the playground does. The folder is self-contained, so it
/// can be opened from disk, zipped or served as it is.
///
/// Each picture is one run of `program` with Rune's own flags, the same path as a
/// `--snap` by hand:
///
/// ```text
/// program [args] --playground Controls/Button --variant 2 --theme dark --scale 2 \
///         --crop storybook-shot --snap <out>/pictures/controls-button.2-disabled.dark.png
/// ```
///
/// Pictures render in parallel, each in its own process, so one that crashes costs only
/// itself. Files from an earlier export are overwritten by name and otherwise left alone.
pub struct Export {
    program: PathBuf,
    args: Vec<OsString>,
    out: PathBuf,
    title: String,
    appearances: Vec<Appearance>,
    scale: f32,
    jobs: usize,
    scenes: Vec<String>,
    progress: Option<Progress>,
}

impl Export {
    /// An export of `program`'s stories into the folder `out`, made if missing: light and
    /// dark, at 2 device pixels a point, up to 8 renders at once.
    pub fn new(program: impl Into<PathBuf>, out: impl Into<PathBuf>) -> Self {
        let jobs = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
        Self {
            program: program.into(),
            args: Vec::new(),
            out: out.into(),
            title: "Storybook".to_owned(),
            appearances: vec![Appearance::Light, Appearance::Dark],
            scale: 2.0,
            jobs,
            scenes: Vec::new(),
            progress: None,
        }
    }

    /// An argument `program` takes before Rune's flags, such as the `--` an app with its own
    /// command line puts in front of them.
    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// The page's title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Which appearances to photograph, in the order the page shows them.
    pub fn appearances(mut self, appearances: &[Appearance]) -> Self {
        self.appearances = appearances.to_vec();
        self
    }

    /// Device pixels a point, as `--scale`. The page shows pictures at their size in points.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            2.0
        };
        self
    }

    /// How many renders run at once.
    pub fn jobs(mut self, jobs: usize) -> Self {
        self.jobs = jobs.max(1);
        self
    }

    /// Also photographs these `AppSpec::scenes` by name, whole window (`--scene NAME`), under
    /// a "Scenes" group.
    pub fn scenes<N: Into<String>>(mut self, names: impl IntoIterator<Item = N>) -> Self {
        self.scenes.extend(names.into_iter().map(Into::into));
        self
    }

    /// Called from the render threads after each picture, with how many are done and how many
    /// there are.
    pub fn on_progress(mut self, f: impl Fn(usize, usize) + Send + Sync + 'static) -> Self {
        self.progress = Some(Box::new(f));
        self
    }

    /// Photographs `stories` ([`Storybook::stories`](crate::Storybook::stories)) and writes
    /// the page. Blocks until every render has ended.
    ///
    /// A picture that fails to render is listed in [`Report::failures`] and marked on the
    /// page; only a folder or page that can't be written is an error.
    pub fn run(&self, stories: &[StoryInfo]) -> Result<Report, ExportError> {
        let pictures = self.out.join(PICTURES);
        std::fs::create_dir_all(&pictures).map_err(|source| ExportError {
            path: pictures.clone(),
            source,
        })?;

        let (mut page, shots) = self.plan(stories);
        let results: Vec<OnceLock<Result<(u32, u32), String>>> =
            shots.iter().map(|_| OnceLock::new()).collect();
        let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|scope| {
            for _ in 0..self.jobs.min(shots.len()) {
                scope.spawn(|| {
                    loop {
                        let at = next.fetch_add(1, Ordering::Relaxed);
                        let Some(shot) = shots.get(at) else { break };
                        let _ = results[at].set(self.render(&shot.args, &self.out.join(&shot.src)));
                        let done = done.fetch_add(1, Ordering::Relaxed) + 1;
                        if let Some(progress) = &self.progress {
                            progress(done, shots.len());
                        }
                    }
                });
            }
        });

        let mut failures = Vec::new();
        for (shot, result) in shots.iter().zip(results) {
            let [group, entry, cell, picture, frame] = shot.at;
            let frame =
                &mut page.groups[group].entries[entry].cells[cell].pictures[picture].frames[frame];
            match result.into_inner() {
                Some(Ok(size)) => frame.size = Some(size),
                Some(Err(reason)) => {
                    failures.push(Failure {
                        picture: shot.name.clone(),
                        reason: reason.clone(),
                    });
                    frame.error = Some(reason);
                }
                None => unreachable!("every shot is rendered before the threads join"),
            }
        }

        let index = self.out.join("index.html");
        std::fs::write(&index, html::page(&page)).map_err(|source| ExportError {
            path: index.clone(),
            source,
        })?;
        Ok(Report {
            index,
            pictures: shots.len() - failures.len(),
            failures,
        })
    }

    /// The page with every picture's place in it, and the render that fills each place.
    fn plan(&self, stories: &[StoryInfo]) -> (Page, Vec<Shot>) {
        let mut page = Page {
            title: self.title.clone(),
            scale: self.scale,
            groups: Vec::new(),
        };
        let mut shots = Vec::new();
        for story in stories {
            let (group, name) = story
                .path
                .rsplit_once('/')
                .unwrap_or(("Stories", story.path));
            let variants: Vec<Option<(usize, &str)>> = if story.variants.is_empty() {
                vec![None]
            } else {
                story
                    .variants
                    .iter()
                    .copied()
                    .enumerate()
                    .map(Some)
                    .collect()
            };
            let times: Vec<f64> = match story.motion {
                Some(motion) => (0..motion.frames)
                    .map(|frame| frame as f64 * motion.seconds / motion.frames as f64)
                    .collect(),
                None => vec![0.0],
            };
            let mut cells = Vec::new();
            for variant in variants {
                let mut pictures = Vec::new();
                for &appearance in &self.appearances {
                    let mut frames = Vec::new();
                    for (frame, &at) in times.iter().enumerate() {
                        let mut file = slug(story.path);
                        let mut what = story.path.to_owned();
                        let mut args = self.args.clone();
                        args.extend(["--playground".into(), story.path.into()]);
                        if let Some((index, variant)) = variant {
                            // By number: a name that is itself a number would pick another.
                            args.extend(["--variant".into(), (index + 1).to_string().into()]);
                            file += &format!(".{}-{}", index + 1, slug(variant));
                            what += &format!(" › {variant}");
                        }
                        file += &format!(".{}", appearance.name());
                        what += &format!(", {}", appearance.name());
                        if story.motion.is_some() {
                            file += &format!(".f{frame:02}");
                            what += &format!(", at {at:.2} s");
                        }
                        if let Some((width, height)) = story.size.or(story.cropped.then_some(ROOM))
                        {
                            let size = format!("{}x{height}", width + COLUMNS);
                            args.extend(["--size".into(), size.into()]);
                        }
                        if story.cropped {
                            args.extend(["--crop".into(), SHOT.into()]);
                        }
                        if at > 0.0 {
                            args.extend(["--at".into(), at.to_string().into()]);
                        }
                        let src = format!("{PICTURES}/{file}.png");
                        self.finish(&mut args, appearance, &src);
                        shots.push(Shot {
                            at: [0, 0, cells.len(), pictures.len(), frame],
                            name: what,
                            src: src.clone(),
                            args,
                        });
                        frames.push(Frame {
                            src,
                            size: None,
                            error: None,
                        });
                    }
                    pictures.push(Picture { appearance, frames });
                }
                cells.push(Cell {
                    variant: variant.map(|(_, name)| name.to_owned()),
                    pictures,
                });
            }
            let entry = Entry {
                name: name.to_owned(),
                path: story.path.to_owned(),
                seconds: story.motion.map(|motion| motion.seconds),
                cells,
            };
            place(&mut page, &mut shots, group, entry);
        }
        for scene in &self.scenes {
            let mut pictures = Vec::new();
            for &appearance in &self.appearances {
                let src = format!("{PICTURES}/scene.{}.{}.png", slug(scene), appearance.name());
                let mut args = self.args.clone();
                args.extend(["--scene".into(), scene.into()]);
                self.finish(&mut args, appearance, &src);
                shots.push(Shot {
                    at: [0, 0, 0, pictures.len(), 0],
                    name: format!("scene {scene}, {}", appearance.name()),
                    src: src.clone(),
                    args,
                });
                pictures.push(Picture {
                    appearance,
                    frames: vec![Frame {
                        src,
                        size: None,
                        error: None,
                    }],
                });
            }
            let entry = Entry {
                name: scene.clone(),
                path: format!("--scene {scene}"),
                seconds: None,
                cells: vec![Cell {
                    variant: None,
                    pictures,
                }],
            };
            place(&mut page, &mut shots, "Scenes", entry);
        }
        (page, shots)
    }

    /// The flags every render ends with.
    fn finish(&self, args: &mut Vec<OsString>, appearance: Appearance, src: &str) {
        args.extend(["--theme".into(), appearance.name().into()]);
        args.extend(["--scale".into(), self.scale.to_string().into()]);
        args.extend(["--snap".into(), self.out.join(src).into_os_string()]);
    }

    /// One render: the picture's size in pixels, or why there is no picture.
    fn render(&self, args: &[OsString], file: &Path) -> Result<(u32, u32), String> {
        // A picture from an earlier export must not stand in for one that fails now.
        let _ = std::fs::remove_file(file);
        let output = Command::new(&self.program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|error| format!("couldn't start {}: {error}", self.program.display()))?;
        if let Some(size) = png_size(file).filter(|_| output.status.success()) {
            return Ok(size);
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        let said: Vec<&str> = stderr
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect();
        let tail = said[said.len().saturating_sub(4)..].join("\n");
        Err(match (output.status.success(), tail.is_empty()) {
            (true, true) => "the render wrote no picture".to_owned(),
            (true, false) => format!("the render wrote no picture:\n{tail}"),
            (false, true) => format!("the render ended with {}", output.status),
            (false, false) => format!("the render ended with {}:\n{tail}", output.status),
        })
    }
}

/// One picture to render, and where it goes on the page: group, entry, cell, picture, frame.
struct Shot {
    at: [usize; 5],
    name: String,
    /// Its file, from the export's folder, as the page links it.
    src: String,
    args: Vec<OsString>,
}

/// Puts `entry` in `group`, made if new, and points the entry's shots (those still at group
/// 0, entry 0 from the end of `shots`) at where it landed.
fn place(page: &mut Page, shots: &mut [Shot], group: &str, entry: Entry) {
    let group_at = match page.groups.iter().position(|g| g.name == group) {
        Some(at) => at,
        None => {
            page.groups.push(Group {
                name: group.to_owned(),
                entries: Vec::new(),
            });
            page.groups.len() - 1
        }
    };
    let entry_at = page.groups[group_at].entries.len();
    let mine: usize = entry
        .cells
        .iter()
        .flat_map(|cell| &cell.pictures)
        .map(|p| p.frames.len())
        .sum();
    let from = shots.len() - mine;
    for shot in &mut shots[from..] {
        shot.at[0] = group_at;
        shot.at[1] = entry_at;
    }
    page.groups[group_at].entries.push(entry);
}

/// A PNG file's width and height in pixels, from its header.
fn png_size(file: &Path) -> Option<(u32, u32)> {
    use std::io::Read;
    let mut header = [0_u8; 24];
    std::fs::File::open(file)
        .ok()?
        .read_exact(&mut header)
        .ok()?;
    if &header[..8] != b"\x89PNG\r\n\x1a\n" || &header[12..16] != b"IHDR" {
        return None;
    }
    let number = |at: usize| {
        u32::from_be_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]])
    };
    Some((number(16), number(20)))
}
