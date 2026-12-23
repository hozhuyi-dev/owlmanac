# Owlmanac 🦉

A night owl's almanac of interesting problems, worked through in code. An owl works best at night; an almanac is a book of tables to look things up in. Each post is a problem worked through late, with its data, code and charts there for readers to check. Live at <https://hozhuyi-dev.github.io/owlmanac/>.

This README is the memory, for me and for AI assistants. Keep it short; record lasting decisions in the right section. Which pipelines a post uses, and how to regenerate them, is in the `README.md` in its folder.

## Design principles

1. **Two jobs: find a post, and find out about me.** Everything on the site serves one of them, or goes. The home page is the index (search, topics, series); About is a summary and the resume, one tap from every page. Haunts, the header's menu of what readers come back to (a game, a puzzle, a tool), is a shortcut to posts.
2. **Elegance is restraint.** One ink, one accent, thin lines, room around everything. The fun is in the words and the drawings of the quiet moments (loading, empty, not found, errors), never in decoration; a quip sits above the plain explanation, never instead of it.
3. **Readers can check the work.** A post ships its data, and the computation runs in the reader's browser (WASM, DuckDB, Pyodide). So the site is static: no server runs Python or Rust, and a backend arrives only with the first post that needs one (see Later).
4. **A post is a folder; producers make, posts consume.** Its prose, components and data live together in `owlmanac-web/src/content/posts/<slug>/`. Two folders produce what posts need (`owlmanac-notebooks`, `owlmanac-wasm`); each generated thing has one owner and one command to regenerate it, listed in the post's own `README.md`. Nothing about a post is registered in a central file: scripts find what to generate from the posts and crates themselves, so adding a post never means editing a list.
5. **Nothing jumps.** Everything takes its final size on first paint, before data, WASM or fonts arrive, at any width: a chart sets `--chart-height`, a table fixes its columns, a figure's one status line (`.figure-status`) is always there, a current label is sized for its bold self. Nothing appears, disappears or changes width as results come in, and nothing overflows a phone.
6. **Content is a file.** A post, its series and its topics are frontmatter; the About summary is `src/content/about.md`; the resume is `public/resume.pdf`. Changing any of them needs no code.

## Brand

- **The mark** is a horned owl seen from behind, perched on a branch (`OWL` in `core/site/owl-art.ts`): filled in the header and the favicon, and the same owl as one continuous line that draws itself while something loads.
- **Icons:** `public/favicon.svg` is the owl alone, inked for the system's theme. iOS shows no SVG favicon, so `npm run icons` draws PNGs from it (the owl in white on a charcoal tile): `favicon-96.png` for tabs and `apple-touch-icon.png` for the home screen. Rerun it when the mark changes.
- **Night and day.** The dark theme is night, when the owl is up and working; the light theme is day, when it sleeps. The header says which on every page: by day the mark gives off a "z z", and under the name is what the owl is up to, a line picked per visit from about three dozen each (`HOURS`), before first paint so it never changes in view. It never wraps: the pick is only from lines that fit on one line beside the nav, so each pool keeps a dozen short ones (18 characters or fewer) for a 320px phone. Every quiet moment has a night and a day version: both are in the page, and the theme hides one (`.by-night`, `.by-day` in `global.css`), so switching theme needs no script.
- **Drawings** for quiet moments are line art on a 32-unit grid, 1.5 stroke, round ends, in `currentColor` (`ART` in `owl-art.ts`): the owl in four poses (from behind, asleep from behind with a "z z", in flight, a barn owl facing you, eyes open), and the night's work (pencil, book, candle, mug, hourglass, lens, feather, branch; a snapped pencil, spilt ink and a knot for errors). Muted, except an error's, in the danger colour.
- **Quips** come in pools (`QUIPS.night` and `QUIPS.day`: busy, empty, lost, broken), deadpan and owlish: by night about working late on a problem, by day about an owl woken too early. One is picked per visit, with the drawing it names. Not about the sky: the site isn't.
- **Type:** Newsreader for the wordmark, titles and headings; Inter for body text; JetBrains Mono for code.
- **Colour:** charcoal dark theme (the default) and warm paper light theme (`#f6f4ef`, not white), one teal accent; every text colour passes WCAG AA, and chart series 3:1, on both. Covers on the home page are redrawn in the theme's colours (a duotone: their charcoal becomes the page, their lines the accent; inverted in light theme) and take their real colours when looked at: hovered, focused, or on a touch screen while crossing the middle of the screen. In light theme a drawn cover (one without `coverCredit`) is shown inverted, light in its own hues, wherever it's seen in colour, the post's page included (`.drawn-cover`), so it never sits as a charcoal card on the paper.

## Tech stack

| Folder | What | Stack |
| --- | --- | --- |
| `owlmanac-web` | The site | Astro, MDX, Vue islands, Observable Plot, three.js, CodeMirror, Pyodide, DuckDB-WASM, pdf.js |
| `owlmanac-notebooks` | Producer: posts' data, and notebook posts; see its [README](owlmanac-notebooks/README.md) | marimo, uv, Polars, Altair, DuckDB, Astropy |
| `owlmanac-wasm` | Producer: WASM engines, and native tools that write data; see its [README](owlmanac-wasm/README.md) | Rust, wasm-bindgen, Web Workers |

## Layout

```
README.md   this file: the memory
CLAUDE.md   points here
owlmanac-web/
  src/content/posts/<slug>/   the post is the feature: index.mdx, its Vue components, cover image, and
                              README.md  how its generated parts are made (required if it has any)
                              cover.mjs  draws cover.png from the post's own data (npm run covers)
                              data/      committed data files, from one documented command
                              wasm/      a generated WASM package used only by this post (not committed)
                              notebook/  a notebook post's generated marimo export (not committed)
  src/content/about.md        the About page's summary
  src/wasm/<crate>/           a generated WASM package two or more posts share (not committed)
  src/content.config.ts       post frontmatter: title, description, pubDate, updatedDate, tags, tools, series,
                              next, haunts, cover, coverAlt, coverCredit, draft, notebook
  scripts/wasm.mjs            builds each WASM crate that names its out (npm run wasm)
  scripts/notebooks.mjs       exports notebook posts into their notebook/ (npm run notebooks)
  scripts/covers.mjs          runs each post's cover.mjs (npm run covers); shared helpers in cover-kit.mjs
  scripts/icons.mjs           draws the PNG icons from public/favicon.svg (npm run icons)
  scripts/stamp.mjs           input hashes, so generators skip what hasn't changed
  scripts/check-posts.mjs     each post's README and size budgets (npm run check:posts)
  notebook-runtime/<version>/ marimo's frontend, shared by every notebook post on that version (not committed)
  integrations/notebooks.mjs  serves each notebook/ and the runtime in dev; copies them into the build for
                              published posts, and only the runtime versions they use
  src/pages/                  routes only: home (the index), posts/[slug], about, rss.xml, 404
  src/layouts/                BaseLayout (<html>, header, footer, duotone filters, the visit's quips),
                              PostLayout (title, meta, contents ending with the series, body, next read),
                              NotebookLayout (a PostLayout whose body is the notebook, grown to its height)
  src/components/site/        the site's own: PostRow, PostCover, PostMeta, SeriesNav, NextRead,
                              TableOfContents, Haunts (the header's menu), Quiet (drawing + quip + explanation),
                              Resume, ThemeSwitch, Icon
  src/components/post/        what posts share: Figure (numbered captions), ChoiceRow (a few choices side by side),
                              RoofMap (a map of every roof), RaceChart and FoundTable (how searches compare),
                              TestsChart (one search as it runs)
  src/core/site/              build time and browser: posts.ts (series, next read, topics), owl-art.ts (the mark,
                              drawings, quips), url.ts (base-aware links), notebook-headings.ts (a notebook
                              post's contents, read from its export)
  src/core/pdf/               browser: pdf-render.ts (pdf.js, loaded only by the resume)
  src/core/duckdb/            browser: duckdb.ts (one database per page, opened by the first query)
  src/core/plot/              browser: use-plot.ts (draw at the container's width), palette.ts (series colours)
  src/core/worker/            browser: lazy-worker.ts (one Comlink worker per page, started by the first call)
  src/core/roof/              the roofs of "The next best guess", what they cost and the searches for the best one,
                              with its own README
  src/core/async/             browser: use-task.ts (pending, error, latest call wins)
  src/styles/global.css       theme tokens, prose, charts, covers, drawings
owlmanac-notebooks/           uv project (marimo pinned); its README holds the notebook conventions
  <slug>/notebook.py          a post's marimo notebook: makes its data, or is the post itself
  <slug>/data/                cached query results, so notebooks run offline (and in the browser)
  notebook.css                the site's fonts and theme tokens, mapped onto marimo's
owlmanac-wasm/                Cargo workspace; its README and each crate's hold their design notes
scripts/changed.mjs           which parts (web, wasm, notebooks) changed since a commit, for CI
.github/workflows/ci.yml      checks each part a pull request changes; deploys run it in full first
.github/workflows/deploy.yml  on push to main: every check, then build and deploy to GitHub Pages
```

## Writing a post

1. Make the post's `data/` with whichever producer fits: a marimo notebook in `owlmanac-notebooks/<slug>/notebook.py`, or a Rust binary in `owlmanac-wasm`. Write only what the charts read. Say how in the post's `README.md` (data, WASM, cover, each with its command; `npm run check:posts` requires it). Or make the notebook the post: give the post folder an `index.md` with frontmatter only and `notebook: <slug>`, and the page is that notebook (see the notebooks [README](owlmanac-notebooks/README.md)); steps 2–4 don't apply.
2. Write `index.mdx`, and put each chart or interactive figure beside it as a Vue component. Bring in one idea at a time, starting from what a reader would do by hand, and once it's clear give it its real name; don't make up terms.
3. Small data (up to a few thousand rows) is JSON, imported into the component: `import strategies from "./data/strategies.json"`. Big or SQL-shaped data is parquet, read through DuckDB: `import stars from "./data/stars.parquet?url"`, passed to a chart that runs `query(\`... FROM ${await parquet(src)}\`)` from `@/core/duckdb/duckdb`. DuckDB-WASM is tens of megabytes, so a post pays for it only when it needs it.
4. A WASM engine runs in a worker beside the post (`engine/`), built from its crate by `npm run wasm`: the crate's `Cargo.toml` names where its package goes, `[package.metadata.owlmanac] out = "src/content/posts/<slug>/wasm"`. Use figures as `<Figure caption="…"><Chart client:visible /></Figure>`; `client:visible` means nothing heavy downloads until a figure scrolls into view.
5. `tags` are topics, the home page's filters: a small set, reused (Algorithms, Puzzles, Astronomy, Data, Structural Engineering; name the kind of engineering, as others may follow). What it's built with goes in `tools` (Rust, WebAssembly, Python). Posts sharing a `series` name are its parts, in `pubDate` order; the next part is the post's next read, else the post sharing most topics outside the series. `next: <slug>` overrides it.
6. Something readers will come back to (a game, a puzzle, a tool) is a haunt: give its figure an id (`<Figure id="play" …>`) and the post `haunts: [{ group: Puzzles, id: play, action: Play }]` (`label` names it in the menu, the post's title by default). It's listed in the header's Haunts menu under its group (Tools first, then alphabetically), and kept in reach in the post's contents as its `action`. `npm run check:posts` fails if the id isn't on the built page.
7. `draft: true` shows the post only in `npm run dev`.
8. Posts are listed newest first by `pubDate`. Give it a time when posts share a day, in UTC and around midday so the shown date is the same everywhere: `pubDate: 2026-11-10T09:00:00Z`.
9. A cover is 1600 × 900 (cards crop to 16:9), with `coverAlt`. A photo needs `coverCredit`; a cover drawn from the post's own data, by its `cover.mjs` (default export: the SVG markup), doesn't. Drawn covers use the dark theme's charcoal (`#2b2b2b`) as their background, which the home page's duotone turns into the page itself, and amber (`INK` in `cover-kit.mjs`) or other colours of their own for their lines, never the site's teal: the duotone is already teal, so a teal cover wouldn't change when looked at. Draw one cover, for the dark page, with colours that still read inverted: light theme shows it inverted everywhere (see Brand), so there's never a light copy to make.

## Commands

```sh
cd owlmanac-web && npm run dev                          # http://localhost:4321/owlmanac/
cd owlmanac-web && npm run build && npm run preview     # the production build
cd owlmanac-notebooks && uv run marimo edit <slug>/notebook.py  # write a notebook
cd owlmanac-web && npm run notebooks                    # export notebook posts (dev and build run it first)
cd owlmanac-web && npm run wasm -- <crate>              # rebuild one crate's package; --force rebuilds all
cd owlmanac-web && npm run notebooks -- <slug>          # re-export one notebook post; --force re-exports all
cd owlmanac-web && npm run covers -- <slug>             # redraw one post's cover; no slug redraws all
cd owlmanac-web && npm run icons                        # redraw the PNG icons after changing favicon.svg
```

`npm run wasm` and `npm run notebooks` skip anything whose inputs haven't changed (a `.stamp` hash in each generated folder), so `npm run dev` starts quickly however many posts there are. Each post's own commands are in its `README.md`.

## Checks

Every pull request into `main` runs CI ([ci.yml](.github/workflows/ci.yml)) on the parts it changes ([scripts/changed.mjs](scripts/changed.mjs)); a change to the WASM crates or the notebooks checks the site too, as it builds from them. A push to `main` runs every check, and the web job's build is the site deployed ([deploy.yml](.github/workflows/deploy.yml)): it's built once, and nothing deploys past a failing check. CI caches the generated folders with their stamps, and Astro's resized images, so a run regenerates only what changed. The same checks, by hand:

```sh
cd owlmanac-web && npm run typecheck && npm run lint && npm test   # astro check, ESLint, Vitest
cd owlmanac-web && uvx ruff@0.17.4 check src && uvx ruff@0.17.4 format --check src   # posts' Python
cd owlmanac-web && npm run build && npm run check:posts            # post READMEs, size budgets
cd owlmanac-wasm && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cd owlmanac-wasm && uvx ruff@0.17.4 check scripts && uvx ruff@0.17.4 format --check scripts
cd owlmanac-notebooks && uv run ruff check . && uv run ruff format --check . && uv run marimo check .
```

- **Web:** ESLint takes the recommended rules (TypeScript, Astro, Vue's essential ones) and enforces that `core/` and `components/` never import a post. Vitest tests sit beside the file they test (`x.ts` → `x.test.ts`) and cover what runs without a browser: everything in `core/` that doesn't need one.
- **Rust:** rustfmt, and clippy with warnings as errors.
- **Python:** Ruff on the notebooks, `owlmanac-wasm/scripts` and the posts' Python, with its defaults, but for two marimo conventions it reads as mistakes (a cell's closing `return`, and its last bare expression, which marimo displays); `marimo check` checks each notebook is a valid app. No type checker: the scripts are few, and NumPy's types miss the mistakes that matter there (shapes).
- **Budgets:** a post's committed files (its folder and its notebook's `data/`) stay under 10 MB, since git keeps every version for good; the build stays under 500 MB, half of GitHub Pages' 1 GB. Past one, move the data out (see Later), don't raise it.
- To make a check required before merging, add it under the repository's branch protection for `main`.

## Conventions

- **One chart, both themes.** Theme colours and fonts are tokens on `:root` in `global.css`, each colour a `light-dark(light, dark)` pair. The site is dark by default; the header's theme switch sets `data-theme` on `<html>` to `light`, or to `auto` to follow the reader's system. Where one theme must compromise, dark wins. Charts take axes and text from `currentColor` and tooltips from `--plot-background`, never a light and a dark copy. Continuous colour scales (turbo, viridis) are chosen per chart; series take muted colours in order from `core/plot/palette.ts`, checked against both themes' backgrounds.
- **Quiet moments use the drawings and quips in `owl-art.ts`.** A page's own is `<Quiet pool="…">` with the plain explanation as its slot. CSS shows two without any script in the island: a chart's empty placeholder (`.chart:empty`, or `.busy` on any figure's waiting place, such as Star Battle's board) draws the owl over a busy quip, and a failed `.figure-status` opens with a broken quip; BaseLayout picks both per visit. A figure is never blank while it waits: it's `.busy` from first paint, at its final size.
- A post's column is `--measure` (44rem, about 75 characters of body text). On wide screens its contents sit a fixed 4rem beside it and the pair is centred, so spare width falls to the margins, never between them.
- The header sticks on wide screens only. On a phone it scrolls away and a post's contents become a bar stuck to the top (sections only, sideways, with a progress line); `scroll-padding-top` follows. A phone keeps the header's layout, down to 320px wide: the theme switch becomes one button that flips night and day (three small buttons are hard to tap), About stays (one tap, always), and below 48rem Haunts folds into a ☰.
- **Haunts is one popover** (`Haunts.astro`): from 48rem a panel under "Haunts ▾", below it a sheet from the right edge. The browser closes it on Escape or a tap outside; its links go to `posts/<slug>/#<id>`, and the scroll padding keeps the place clear of what sticks.
- **A post's contents end with its actions**: a jump to each haunt (▷ and its `action`), then its layout's controls (a notebook's Show code). Under the list each is an icon and its word; in the phone's bar, the icon alone. An action marks nothing as current: it isn't a section.
- **A post's series comes last in its contents** (`SeriesNav`), after the sections and actions, which are used more. Wide, it's "Part 2 of 3", the series' name and every part, always in view rather than folded; in the phone's bar, an icon after the actions, opening a menu that drops from the bar at the right edge and follows it. In the bar, one short rule (clear of its top and foot) sets the icons off from the sections, whichever icons there are.
- Fonts load through Astro's Fonts API (`fonts` in `astro.config.mjs`, from the Fontsource packages, latin only): BaseLayout's `<Font>` tags inline the `@font-face` rules, preload body and heading fonts, and add fallbacks sized to match, with `font-display: fallback`, so text never visibly swaps font or reflows. The notebook export copies the same files (`scripts/notebooks.mjs`, `notebook.css`).
- **Figures are made for a thumb.** Check each at 320px and 375px in a phone viewport, in WebKit too (iOS), and tap it, not just click it:
  - A quick second tap is a second press, never a zoom: `global.css` gives every control `touch-action: manipulation`. A double tap zooms the page, and a zoomed page scrolls sideways; pinching still zooms.
  - Hover styles go inside `@media (hover: hover)`: on a touch screen, hover sticks to the last thing tapped. Something tapped quickly (a board's cells) also turns off the tap flash and text selection (`-webkit-tap-highlight-color`, `user-select`). Instructions say "tap" on a touch screen (`(hover: none)`).
  - A figure's controls stay on one row down to 320px: shorten labels ("New puzzle" becomes "New") and share the width, measured on the figure (`container-type: inline-size`, `@container`), not the screen, whose breakpoints miss widths in between. Controls a thumb taps are 2.5rem tall.
  - A figure whose controls change its drawing keeps both on screen at once: aim for 550px in all, and test in windows of 1366×625 (a small laptop) and 375×553 (a small phone, its browser's bars showing). The drawing gives way, not the controls: `height: clamp(least, 100svh - the rest, most)`.
  - Something to drag inside a figure the page scrolls past is an HTML button of its own with `touch-action: none`, laid over a drawing that keeps `pan-y`; whatever can be dragged can also be set with a slider or the arrow keys.
  - A chart takes the column's width, and its legend goes underneath (`orient="bottom"`, horizontal), never beside it, where it takes half a phone's width. A chart whose x and y share units keeps square cells by widening the longer axis's domain (see the notebooks [README](owlmanac-notebooks/README.md)), not by a fixed size that scrolls sideways.
- PDFs are drawn into the page with pdf.js (`core/pdf`, as in bizzy), never a browser's own viewer.
- Links go through `url()`: the site is served under `/owlmanac/`. Moving to an org site or a custom domain changes only `site` and `base` in `astro.config.mjs`.
- Cast int64 columns in SQL (`::DOUBLE`): DuckDB returns them as BigInt.
- Parquet files are never inlined as data URIs (`assetsInlineLimit`), so DuckDB always fetches a URL.
- One environment: local dev and GitHub Pages. No secrets, so no `.env`.
- `core/` and `components/` never import a post. Everything starts in its post, and moves out when a second post needs it. The same goes for WASM: a package starts in its post's `wasm/` and moves to `src/wasm/<crate>/` when a second post uses it.
- `.astro` unless it needs JS in the browser; then `.vue`, as an island.
- Each island is its own Vue app, so islands share state through module-level singletons, not `provide/inject`. Islands also render at build, where `Worker` doesn't exist: create workers on first use, never at import.
- No TanStack Query. Results are deterministic and sessions stateful, so posts use a small latest-wins task helper; Comlink carries worker calls.
- WASM packages are generated by `npm run wasm`, which builds every crate that names an `out` and which `npm run dev` and `npm run build` run first, so both need Rust and wasm-pack. They aren't committed.
- Notebook posts are exported by `npm run notebooks`, which `npm run dev` and `npm run build` also run first, so both need uv. A draft's export is never copied into the build.
- **marimo's frontend is shared, per version.** It's 30 MB, the same for every notebook, so it lives once in `notebook-runtime/<marimo version>/` and each export points there; a post keeps only its page, data and fonts (about 3 MB). marimo works out `mo.notebook_location()` from its Python worker's URL, so the runtime starts the worker from the page's `assets/` (a one-line module importing the real one); `npm run notebooks` patches that one URL and stops if a new marimo builds it differently.
- **Upgrading marimo moves every notebook.** Bump the pin, re-export (`npm run notebooks -- --force`), and check each notebook post; the build publishes only the runtime versions posts use. A notebook that can't move yet stays behind with its own environment pinning the old marimo (PEP 723), pointing at the old version's runtime: built when first needed.
- **A notebook post is laid out as any post.** Title, contents, cover, then the notebook in the post's column (44rem) in place of the prose, its code hidden until a reader asks for it with "Show code", kept in reach in the post's contents (see the notebooks README). Inside posts, `notebook.css` lines the notebook up with the title: no side padding around marimo's column, no room above it, prose cells without padding or a box (even hovered or focused, so text never shifts), the site's prose sizes, and marimo's menu moved to the notebook's end beside its badge. These rules match marimo's classes, so check them after a marimo upgrade.
- **A notebook post has the site's contents, not marimo's outline.** Inside a frame grown to the notebook's height, marimo's floating outline is fixed to the frame, so it would sit partway down the notebook and never follow the page. `notebook.css` hides it in posts (matched by its classes; check it after a marimo upgrade). `NotebookLayout` reads the h2s and h3s, with their ids, from the export's embedded outputs at build time, so the contents are there on first paint. `TableOfContents` finds those headings inside the frame, and scrolls the page to them, including for a `#section` in the address.
- **A notebook frame shows once it has painted.** Until then the browser shows the frame's blank first document, backed with white on a dark page, so the frame stays transparent (keeping its size) until the export marks it `data-painted`.

## Later, only when needed

- **`owlmanac-infra/`** (CDK, TypeScript): S3 + CloudFront for datasets past GitHub's 100 MB file limit, read by DuckDB-WASM with range requests (CORS exposing `Content-Range`). Pages stay on GitHub Pages, so URLs keep `/owlmanac/`; only heavy files move: big data first, then the marimo runtime (versioned and immutable, so it can be cached for good). A notebook's own page stays on Pages, as the post reads into its frame. Deploys upload with a GitHub OIDC role, so there's still no stored secret. Due near the 500 MB budget: with 30 MB fixed (site and runtime) and about 2.8 MB per notebook post like Mapping the Milky Way, that's about 160 notebook posts.
- **`owlmanac-lambda/`** (Go): only for what must hold a secret or state, e.g. a Claude-powered feature or a newsletter.
- Comments: giscus (GitHub Discussions), no backend.
- Full-text search (Pagefind) once titles, descriptions and topics aren't enough to find a post (around 30–50 posts). Drive it from the existing search box and rows; a notebook post is an iframe, so index its prose separately.
- The home page lists every post, filtered in the browser; no pagination, which would hide posts from the search. Past about 300 posts, render the newest and load the rest from a JSON index on first search.

## Now

The redesign is in: the owl mark, the home page as an index with search and topics, series and next read, the phone contents bar, quips and drawings, and the About page drawing the resume with pdf.js.

**Planned series: "The next best guess"** (working name), on optimising with few tests: an engineer gives a cost, parameters with limits and any solver, and the engine suggests the best design. Structures are one application, not the subject.

1. *Twenty tries*: the problem; the reader against grid, random and genetic search, and changing one parameter at a time, on a hidden landscape. The score is how few tests it takes to get within 1% of the best. Our engine isn't in it yet. Drafted in `twenty-tries`. The reader sets the price of a joint, which moves the best roof; the roofs and their costs are shared by the series in `core/roof`.
2. *A surface through a few points*: from a quadratic, to a guess from the nearest tests, to its doubt, and only then the name for both, a Gaussian process. How far a test counts is told as how fast the cost can change. Drafted in `a-surface-through-a-few-points`. The surface is overconfident (its 95% band holds 80 to 90%), and with spread-out tests its cheapest-looking roof stays over 3% off however many there are.
3. *Where to look next*: choosing the next test, which completes the engine; the race again with it in, stopping, limits, and two harder problems raced beforehand. Drafted in `where-to-look-next`. Within 20 tests the engine finds the best roof in 97% of searches; the same surface used only for its cheapest guess 52%, or only for its doubt 8%.
4. *Plugging in a roof* (haunt): the reader shapes a roof in 3D and the engine designs the truss under it, live. Drafted in `plugging-in-a-roof`. Member sizes stay inside the solver; the engine sees only bays and the letters of the depth's formula. Its loads add snow and downward wind to the first three posts' maintenance and uplift, in EN 1990's combinations. The haunt is named "Space truss roof designer", to leave room for other roof designers. It opens on a canopy, as a depth that varies makes that 3% cheaper, and the first roof not at all. It ignores the engine's stopping rule, which on the canopy leaves one search in three over 1% off: tests here are nearly free, so it always runs 60.
5. *Bring your own solver* (haunt): the reader's Python function, run in the browser by Pyodide. Drafted in `bring-your-own-solver`. It returns a cost, and optionally how much of each limit the design uses (1 is all of it), or None if it can't be done. Python only, no entering results by hand. Saying how much of each limit is what matters: on the bracket it's 0.5% off after 40 tests, against 90% for the usual trick of returning a million. The haunt is named "Python function optimiser". A Python package of the engine, for solvers a browser can't reach, would be the next step.

The objective is cost only: steel by weight plus a rate per node. A search stops at the reader's budget, or once the engine expects next to nothing more. The engines are built: `next-guess` and `space-truss` in `owlmanac-wasm`.
