# @portfolio/ssh

Native Rust portfolio TUI using Ratatui and Crossterm. It renders the same shared content
as the website, with the existing ASCII lettering, warp backgrounds, project cards,
experience timeline, blog reader, portrait, help modal, keyboard navigation and mouse controls.

The Rust source is separated into terminal setup, input/state, routing, canvas, theme,
images, Markdown and individual page modules. The SSH protocol and PTY supervision live
in the separate [gateway app](../ssh-server/README.md).

## Scripts

Run inside the repository's Nix devshell.

| Script       | Purpose                                                             |
| ------------ | ------------------------------------------------------------------- |
| `content`    | Export published shared content to the build snapshot               |
| `dev`        | Export content, then run the native CLI through Cargo               |
| `dev:drafts` | Run locally with unpublished drafts included                        |
| `build`      | Build the current platform release to `dist/portfolio-<os>-<arch>`  |
| `build:all`  | Build Linux x64/arm64 and the current macOS platform, if applicable |
| `typecheck`  | Check Rust targets with Cargo                                       |
| `test`       | Run routing, UI, input, reader and terminal-text checks             |

The root `pnpm build:ssh` coordinates both native apps through Turborepo. To build a
particular target or output directory:

```sh
pnpm --filter @portfolio/ssh content
pnpm --filter @portfolio/ssh build --target linux-x64 --outdir /tmp/portfolio-release
```

The Linux binary is statically linked with musl for portability to the Debian GCP host.
The ASCII font data is adapted from OpenTUI 0.5.12 under MIT; its attribution is embedded
in `portfolio --licenses` and included in each deployment archive. OpenTUI and Bun are no
longer runtime or build dependencies.

## Usage

```sh
portfolio [path] [--images auto|blocks|ascii|alt] [--motion|--no-motion]
pnpm dev:ssh -- /blog --images ascii
```

Paths accept `/`, `/projects`, `/experience`, `/blog`, `/blog/<slug>`,
`/blog/category/<category>`, `/about`, `/contact`, or a bare article slug. Unknown paths
render the 404 page. Local `SSH_ORIGINAL_COMMAND` remains a fallback route when no path
argument is supplied.

| Keys                                      | Action                               |
| ----------------------------------------- | ------------------------------------ |
| `1`–`6`, Tab / Shift+Tab                  | Change primary page                  |
| Arrows, `h/j/k/l`                         | Select, change categories, or scroll |
| Enter                                     | Follow selection or copy a link      |
| Esc / Backspace                           | Back; dismiss help                   |
| PageUp / PageDown, Ctrl+U / Ctrl+D, `g/G` | Scroll                               |
| `i`                                       | Cycle image modes                    |
| `m`                                       | Toggle motion                        |
| `y/Y`                                     | Copy selected link using OSC 52      |
| `?`                                       | Show help                            |
| `q`, Ctrl+C                               | Exit and restore the terminal        |

Mouse clicks, hover, wheel scrolling and terminal resizing are supported. OSC 8 links
are clickable in supporting terminals. Auto images negotiate Kitty/Sixel/iTerm2 support
and fall back to Unicode blocks. Auto mode uses blocks under tmux by default. Set
`OPENTUI_IMAGE_PROTOCOL=kitty|sixel|blocks` to override auto mode. ASCII and alt text work
in simpler terminals. Native image rendering depends on the terminal.

`PORTFOLIO_IMAGES` selects the initial image mode. `PORTFOLIO_MOTION=0|1` overrides the
motion default; motion starts off when SSH environment markers are present. CLI flags
take precedence. Remote sessions always start still, with `m` available to visitors.

`--snapshot WIDTH HEIGHT` emits deterministic cell JSON without a terminal.
`--content FILE` overrides embedded content locally, for fixtures or previewing content;
visitors cannot pass either flag through the SSH gateway.
