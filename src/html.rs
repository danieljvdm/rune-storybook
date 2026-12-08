//! The export's page: one static file over the pictures, grouped as the playground groups
//! its stories.

use std::fmt::Write as _;

use rune::playground::slug;

use crate::export::Appearance;

pub(crate) struct Page {
    pub(crate) title: String,
    /// Device pixels a point: pictures show at their size in points.
    pub(crate) scale: f32,
    pub(crate) groups: Vec<Group>,
}

/// A story group, by its whole path: `Marks/Job`.
pub(crate) struct Group {
    pub(crate) name: String,
    pub(crate) entries: Vec<Entry>,
}

/// A story, or a scene.
pub(crate) struct Entry {
    pub(crate) name: String,
    /// How to open it: the story's path, or `--scene NAME`.
    pub(crate) path: String,
    /// Its motion's span, when its pictures are frames.
    pub(crate) seconds: Option<f64>,
    pub(crate) cells: Vec<Cell>,
}

/// One variant of a story.
pub(crate) struct Cell {
    pub(crate) variant: Option<String>,
    pub(crate) pictures: Vec<Picture>,
}

/// A variant in one appearance: a still, or a motion's frames.
pub(crate) struct Picture {
    pub(crate) appearance: Appearance,
    pub(crate) frames: Vec<Frame>,
}

pub(crate) struct Frame {
    /// The file, from the page's folder.
    pub(crate) src: String,
    /// In pixels, once rendered.
    pub(crate) size: Option<(u32, u32)>,
    /// Why there is no picture.
    pub(crate) error: Option<String>,
}

const CSS: &str = r#"
:root { color-scheme: light dark; --bg: #f2f2ef; --panel: #ffffff; --ink: #161616; --sub: #6d6d6a; --line: rgba(0,0,0,.1); --mark: #1f3bdb; --bad: #b3261e; }
@media (prefers-color-scheme: dark) { :root { --bg: #111112; --panel: #1b1b1c; --ink: #f1f1ef; --sub: #9b9b97; --line: rgba(255,255,255,.12); --mark: #9aa8ff; --bad: #ff8a80; } }
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--ink); font: 13px/1.45 ui-sans-serif, system-ui, -apple-system, "Segoe UI", sans-serif; -webkit-font-smoothing: antialiased; }
button, input, select { font: inherit; color: inherit; }
header { position: sticky; top: 0; z-index: 2; display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; min-height: 48px; padding: 8px 20px; background: var(--bg); border-bottom: 1px solid var(--line); }
h1 { margin: 0; font-size: 14px; font-weight: 600; }
.count { color: var(--sub); margin-right: auto; }
#q { width: 200px; height: 28px; padding: 0 8px; border: 1px solid var(--line); border-radius: 6px; background: var(--panel); }
.seg { display: inline-flex; border: 1px solid var(--line); border-radius: 6px; overflow: hidden; background: var(--panel); }
.seg button { height: 26px; padding: 0 10px; border: 0; background: none; color: var(--sub); cursor: pointer; }
.seg button[aria-pressed=true] { background: var(--line); color: var(--ink); }
.layout { display: grid; grid-template-columns: 220px minmax(0, 1fr); }
nav { position: sticky; top: 49px; align-self: start; max-height: calc(100vh - 49px); overflow: auto; padding: 14px 12px 40px 20px; }
nav a { display: block; padding: 2px 0; color: var(--sub); text-decoration: none; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
nav a:hover { color: var(--ink); }
nav a.g { margin-top: 12px; color: var(--ink); font-weight: 600; }
main { min-width: 0; padding: 0 24px 80px 12px; }
section > h2 { margin: 26px 0 10px; font-size: 11.5px; font-weight: 600; letter-spacing: .06em; text-transform: uppercase; color: var(--sub); }
article { margin-bottom: 14px; padding: 14px 16px 16px; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; scroll-margin-top: 60px; }
h3 { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 10px; margin: 0 0 12px; font-size: 13px; font-weight: 600; }
h3 code { font: 11px ui-monospace, SFMono-Regular, Menlo, monospace; font-weight: 400; color: var(--sub); }
.cells { display: flex; flex-wrap: wrap; gap: 18px 24px; align-items: flex-start; }
.cell { min-width: 0; max-width: 100%; }
.v { margin-bottom: 6px; font-size: 12px; color: var(--sub); }
.pair { display: flex; flex-wrap: wrap; gap: 8px; align-items: flex-start; }
figure { position: relative; margin: 0; max-width: 100%; border: 1px solid var(--line); border-radius: 6px; overflow: hidden; line-height: 0; }
figure img { display: block; max-width: 100%; height: auto; }
.moves figure img { display: none; }
.moves figure img.on { display: block; }
.moves.strip figure { display: flex; gap: 1px; overflow-x: auto; background: var(--line); }
.moves.strip figure img { display: block; flex: none; max-width: none; }
html[data-show=light] figure.dark, html[data-show=dark] figure.light { display: none; }
.transport { display: flex; align-items: center; gap: 8px; margin-top: 6px; color: var(--sub); font-size: 12px; }
.transport button { height: 22px; padding: 0 8px; border: 1px solid var(--line); border-radius: 5px; background: none; cursor: pointer; }
.transport input { flex: 1; min-width: 80px; max-width: 220px; accent-color: var(--ink); }
.transport .t { min-width: 5ch; font: 11px ui-monospace, SFMono-Regular, Menlo, monospace; }
.failed { max-width: 360px; padding: 10px 12px; color: var(--bad); font: 11px/1.4 ui-monospace, SFMono-Regular, Menlo, monospace; white-space: pre-wrap; overflow-wrap: anywhere; }
[hidden] { display: none !important; }
@media (max-width: 760px) { .layout { display: block; } nav { display: none; } main { padding-left: 16px; } }
"#;

const JS: &str = r#"
const root = document.documentElement;
const shows = [...document.querySelectorAll('[data-show-set]')];
for (const b of shows) b.onclick = () => {
  root.dataset.show = b.dataset.showSet;
  for (const x of shows) x.setAttribute('aria-pressed', x === b);
};
const q = document.getElementById('q');
q.oninput = () => {
  const words = q.value.toLowerCase().split(/\s+/).filter(Boolean);
  for (const a of document.querySelectorAll('article')) a.hidden = !words.every(w => a.dataset.name.includes(w));
  for (const s of document.querySelectorAll('main section')) s.hidden = !s.querySelector('article:not([hidden])');
  for (const l of document.querySelectorAll('nav a[href]')) {
    const to = document.getElementById(l.getAttribute('href').slice(1));
    l.hidden = !to || to.hidden;
  }
};
let rate = 1;
const rates = [...document.querySelectorAll('[data-rate]')];
for (const b of rates) b.onclick = () => {
  rate = +b.dataset.rate;
  for (const x of rates) x.setAttribute('aria-pressed', x === b);
};
// A cell that moves: its figures hold one image a frame, and one clock shows the same frame in each.
const players = [...document.querySelectorAll('.moves')].map(cell => {
  const seconds = +cell.dataset.seconds;
  const reels = [...cell.querySelectorAll('figure')].map(f => [...f.querySelectorAll('img')]);
  const n = Math.max(1, ...reels.map(r => r.length));
  const [play, frames] = cell.querySelectorAll('.transport button');
  const range = cell.querySelector('.transport input');
  const time = cell.querySelector('.t');
  const p = { at: 0, playing: true, seen: false, frame: -1, loaded: false };
  const show = () => {
    const i = Math.min(n - 1, Math.floor(p.at / seconds * n));
    if (i !== p.frame) {
      for (const r of reels) { r[p.frame]?.classList.remove('on'); r[i]?.classList.add('on'); }
      p.frame = i;
    }
    range.value = i;
    time.textContent = (i * seconds / n).toFixed(2) + ' s';
  };
  const load = () => {
    if (p.loaded) return;
    p.loaded = true;
    for (const r of reels) for (const img of r) if (img.dataset.src) img.src = img.dataset.src;
  };
  play.onclick = () => { p.playing = !p.playing; play.textContent = p.playing ? 'Pause' : 'Play'; };
  frames.onclick = () => { load(); frames.setAttribute('aria-pressed', cell.classList.toggle('strip')); };
  range.oninput = () => { p.playing = false; play.textContent = 'Play'; p.at = (+range.value + 0.5) * seconds / n; show(); };
  p.step = dt => { if (p.playing && p.seen) { p.at = (p.at + dt * rate) % seconds; show(); } };
  new IntersectionObserver(es => { p.seen = es[0].isIntersecting; if (p.seen) load(); }).observe(cell);
  show();
  return p;
});
let last = performance.now();
const tick = now => {
  const dt = Math.min(0.25, (now - last) / 1000);
  last = now;
  for (const p of players) p.step(dt);
  requestAnimationFrame(tick);
};
requestAnimationFrame(tick);
"#;

/// `text` for an element's content or a quoted attribute.
fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

pub(crate) fn page(page: &Page) -> String {
    let entries: usize = page.groups.iter().map(|group| group.entries.len()).sum();
    let pictures: usize = page
        .groups
        .iter()
        .flat_map(|group| &group.entries)
        .flat_map(|entry| &entry.cells)
        .flat_map(|cell| &cell.pictures)
        .map(|picture| picture.frames.len())
        .sum();
    let title = esc(&page.title);
    let mut out = String::new();
    // Writing to a String can't fail.
    let _ = write!(
        out,
        r#"<!doctype html>
<html lang="en" data-show="both">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="generator" content="rune-storybook">
<title>{title}</title>
<style>{CSS}</style>
</head>
<body>
<header>
<h1>{title}</h1>
<span class="count">{entries} stories · {pictures} pictures</span>
<input id="q" type="search" placeholder="Filter" aria-label="Filter stories">
<span class="seg" role="group" aria-label="Appearance">
<button data-show-set="both" aria-pressed="true">Both</button><button data-show-set="light" aria-pressed="false">Light</button><button data-show-set="dark" aria-pressed="false">Dark</button>
</span>
<span class="seg" role="group" aria-label="Motion speed">
<button data-rate="1" aria-pressed="true">1×</button><button data-rate="0.5" aria-pressed="false">½×</button><button data-rate="0.25" aria-pressed="false">¼×</button><button data-rate="0.1" aria-pressed="false">⅒×</button>
</span>
</header>
<div class="layout">
<nav aria-label="Stories">
"#
    );
    for group in &page.groups {
        let _ = writeln!(
            out,
            r##"<a class="g" href="#g-{}">{}</a>"##,
            slug(&group.name),
            esc(&group.name.replace('/', " › "))
        );
        for entry in &group.entries {
            let _ = writeln!(
                out,
                r##"<a href="#{}">{}</a>"##,
                anchor(entry),
                esc(&entry.name)
            );
        }
    }
    out.push_str("</nav>\n<main>\n");
    for group in &page.groups {
        let _ = writeln!(
            out,
            r#"<section id="g-{}"><h2>{}</h2>"#,
            slug(&group.name),
            esc(&group.name.replace('/', " › "))
        );
        for entry in &group.entries {
            article(&mut out, group, entry, page.scale);
        }
        out.push_str("</section>\n");
    }
    let _ = write!(
        out,
        "</main>\n</div>\n<script>{JS}</script>\n</body>\n</html>\n"
    );
    out
}

fn anchor(entry: &Entry) -> String {
    format!("s-{}", slug(&entry.path))
}

fn article(out: &mut String, group: &Group, entry: &Entry, scale: f32) {
    let name = format!("{} {}", group.name, entry.name).to_lowercase();
    let _ = writeln!(
        out,
        r#"<article id="{}" data-name="{}"><h3>{} <code>{}</code></h3><div class="cells">"#,
        anchor(entry),
        esc(&name),
        esc(&entry.name),
        esc(&entry.path)
    );
    for cell in &entry.cells {
        match entry.seconds {
            Some(seconds) => {
                let _ = write!(out, r#"<div class="cell moves" data-seconds="{seconds}">"#);
            }
            None => out.push_str(r#"<div class="cell">"#),
        }
        if let Some(variant) = &cell.variant {
            let _ = write!(out, r#"<div class="v">{}</div>"#, esc(variant));
        }
        out.push_str(r#"<div class="pair">"#);
        let mut frames = 0;
        for picture in &cell.pictures {
            frames = frames.max(picture.frames.len());
            let appearance = picture.appearance.name();
            let _ = write!(out, r#"<figure class="{appearance}">"#);
            for (at, frame) in picture.frames.iter().enumerate() {
                let alt = match &cell.variant {
                    Some(variant) => format!("{} › {variant}, {appearance}", entry.name),
                    None => format!("{}, {appearance}", entry.name),
                };
                match (&frame.error, frame.size) {
                    (None, Some((width, height))) => {
                        // A motion's later frames load when the cell first shows.
                        let (src, on) = match (entry.seconds.is_some(), at) {
                            (true, 0) => ("src", r#" class="on""#),
                            (true, _) => ("data-src", ""),
                            (false, _) => ("src", ""),
                        };
                        let lazy = if entry.seconds.is_some() {
                            ""
                        } else {
                            r#" loading="lazy""#
                        };
                        let _ = write!(
                            out,
                            r#"<img{on} {src}="{}" width="{}" height="{}" alt="{}"{lazy}>"#,
                            esc(&frame.src),
                            (width as f32 / scale).round(),
                            (height as f32 / scale).round(),
                            esc(&alt)
                        );
                    }
                    (error, _) => {
                        let reason = error.as_deref().unwrap_or("not rendered");
                        let _ = write!(out, r#"<div class="failed">{}</div>"#, esc(reason));
                    }
                }
            }
            out.push_str("</figure>");
        }
        out.push_str("</div>");
        if entry.seconds.is_some() {
            let _ = write!(
                out,
                r#"<div class="transport"><button>Pause</button><input type="range" min="0" max="{}" step="1" value="0" aria-label="Frame"><span class="t"></span><button aria-pressed="false">Frames</button></div>"#,
                frames.saturating_sub(1)
            );
        }
        out.push_str("</div>\n");
    }
    out.push_str("</div></article>\n");
}
