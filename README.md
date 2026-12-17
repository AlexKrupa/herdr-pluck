# Herdr Pluck

Herdr Pluck is a Herdr plugin for quickly copying visible terminal tokens or opening visible URLs with short keyboard hints, inspired by `tmux-fingers`.

Invoke an action while a pane is focused and type the displayed hint for the item you want. The pluck action copies the selected text to your system clipboard, while the URL action opens the selection in your default browser. Escape or Ctrl-C cancels.

![Herdr Pluck demo](artifacts/pluck-demo-themed.gif)

## Fork

Fork of [rmarganti/herdr-pluck](https://github.com/rmarganti/herdr-pluck). Differences:

- An uppercase hint runs [`[open]` command](#open-action) on the match instead of copying it.
  One keybinding covers copy and open. We use `shift` because herdr keybindings are global 
  and would swallow `alt`.
- A `'` before a hint also runs the `[open]` command, with `HERDR_PLUCK_ACTION=review`. One
  command can then open a file in an editor or in a review tool.
- Every pane in the temporary tab shows its own text, instead of only the pane you invoked from.
- Hints are ordered for a split keyboard on QWERTY. The easiest hints use the home row keys of the
  index, middle, and ring fingers (`f d s j k l`). A two-letter hint uses one hand when it can,
  and prefers a roll toward the index finger, for example `df`. The newest output, at the bottom
  of the pane, gets the easiest hints. Above the hint capacity, matches drop from the top.
- A `pluck-all` action hints matches in every pane of the tab at once. The panes take the easy
  hints in turn, from the bottom of each pane, so one pane cannot use them all. The `[open]`
  command runs in the directory of the pane the match came from.
- Herdr pane and tab ids such as `w2D:p25` and `w2D:tF` are hinted. An uppercase hint on one
  [jumps to that pane or tab](#jump-to-a-herdr-pane-or-tab) instead of running the `[open]` command.
- A failure shows a Herdr toast and goes to a [log file](#troubleshooting), because the picker
  tab closes before you can read its stderr.
- The build always compiles from source, because this fork doesn't publish release binaries.
- Upstream's `open-url` action is still available: lowercase hints unchanged, uppercase hint 
  has the `[open]` behavior too.

## Requirements

- Herdr 0.7.4 or newer
- For release installs, a download tool:
    - `curl` or `wget`
- Rust/Cargo only when forcing a source build or when no matching prebuilt binary is available
- For copying, a system clipboard command:
    - macOS: `pbcopy`
    - Linux Wayland: `wl-copy`
    - Linux X11: `xclip` or `xsel`
- For opening URLs:
    - macOS: `open`
    - Linux: `xdg-open`

## Install

From the remote repository:

```bash
herdr plugin install rmarganti/herdr-pluck
```

Published releases provide prebuilt binaries for these targets:

- macOS Apple Silicon: `aarch64-apple-darwin`
- Linux x86_64: `x86_64-unknown-linux-musl`

To install a specific branch, tag, or commit, pass `--ref`:

```bash
herdr plugin install rmarganti/herdr-pluck --ref main
```

Install first downloads the GitHub Release asset matching the version in `herdr-plugin.toml`. If that asset is unavailable, it falls back to a local Cargo build when Rust is available.

From this checkout:

```bash
herdr plugin link .
```

By default, linking also installs the prebuilt binary matching `herdr-plugin.toml`. To build the checked-out source instead:

```bash
HERDR_PLUCK_BUILD_FROM_SOURCE=1 herdr plugin link .
```

> [!NOTE]
> This fork publishes no release binaries, so `herdr-plugin.toml` sets
> `HERDR_PLUCK_BUILD_FROM_SOURCE=1` for you. Install and link always compile the checked-out source,
> and the release-asset download above never runs.

Verify Herdr can see the action:

```bash
herdr plugin action list --plugin rmarganti.herdr-pluck
```

The action ids are:

```text
rmarganti.herdr-pluck.pluck
rmarganti.herdr-pluck.pluck-all
rmarganti.herdr-pluck.open-url
```

## Keybinding

Add a Herdr `plugin_action` binding to your Herdr config, choosing any free key you prefer:

```toml
[[keys.command]]
key = "prefix+q"
type = "plugin_action"
command = "rmarganti.herdr-pluck.pluck"
description = "pluck visible token"
```

To bind the all-panes action separately:

```toml
[[keys.command]]
key = "prefix+Q"
type = "plugin_action"
command = "rmarganti.herdr-pluck.pluck-all"
description = "pluck visible token from any pane"
```

To bind the dedicated URL action separately:

```toml
[[keys.command]]
key = "prefix+o"
type = "plugin_action"
command = "rmarganti.herdr-pluck.open-url"
description = "open visible URL"
```

Reload Herdr config after editing:

```bash
herdr server reload-config
```

## Usage

1. Focus a Herdr pane containing a URL, path, commit SHA, UUID, IP address, long numeric identifier, hex literal, Kubernetes reference, Git status path, branch, or diff path.
2. Invoke `rmarganti.herdr-pluck.pluck` through your keybinding or Herdr's plugin action command.
3. Herdr Pluck opens a temporary picker tab that mirrors the source layout and shows hints over copyable text in the target pane.
4. Type the shown one- or two-letter hint to copy that token and close the picker.
5. Press Escape or Ctrl-C to cancel without copying.

The `open-url` action uses the same picker flow, but shows only `http://`, `https://`, and `file://` URLs and opens the selected URL through the system default handler without changing the clipboard.

You can also invoke either action from the CLI:

```bash
herdr plugin action invoke rmarganti.herdr-pluck.pluck
herdr plugin action invoke rmarganti.herdr-pluck.open-url
```

## What gets matched

Herdr Pluck recognizes these built-in token types, in priority order:

1. URLs (`url`)
2. Git status paths, Git upstream branch names, and diff paths (`git-status`, `git-status-branch`, `diff`)
3. Kubernetes resource references such as `pod/nginx` or `deployment.apps/frontend` (`kubernetes`)
4. File paths (`path`)
5. Herdr pane and tab ids such as `w2D:p25` or `w2D:tF` (`herdr-id`)
6. UUIDs (`uuid`)
7. Deployment-managed Kubernetes pod names (`kubernetes-pod`)
8. Git SHAs (`git-sha`)
9. Hex literals such as `0xdeadBEEF` (`hex`)
10. IPv4 addresses (`ipv4`)
11. Long numeric identifiers (`number`)

All built-ins are enabled by default. To pick them, list their names in the global config. A
built-in that is not in the list is off:

```toml
[builtins]
enabled = ["url", "git-status", "git-status-branch", "diff", "path", "herdr-id", "uuid", "git-sha"]
```

The list applies to the pluck actions. The `open-url` action always uses the URL matcher.

Custom global patterns can be added in the plugin config directory:

```bash
CONFIG_DIR="$(herdr plugin config-dir rmarganti.herdr-pluck)"
$EDITOR "$CONFIG_DIR/config.toml"
```

Example:

```toml
[[patterns]]
name = "jira"
regex = "\\b[A-Z][A-Z0-9]+-[0-9]+\\b"
priority = 25
```

Project-local patterns are also enabled by default. Herdr Pluck looks for `.herdr-pluck.toml` from the focused pane's working directory up to the Git root. Disable or customize this in the global config:

```toml
[project]
patterns = true
pattern_files = [".herdr-pluck.toml"]
```

Project-local config files use the same `[[patterns]]` shape as global config. Pattern precedence for equal-priority overlaps is project-local, then global, then built-ins.

`regex` uses Rust regular expression syntax. If a named capture called `match` is present, only that capture is copied; otherwise the whole regex match is copied:

```toml
[[patterns]]
name = "trace-id"
regex = "trace_id=(?<match>[A-Za-z0-9_-]+)"
priority = 25
```

For `trace_id=abc123`, this pattern highlights and copies only `abc123`.

Lower `priority` values win overlapping matches. If omitted, custom pattern priority defaults to `25`.

When identical text appears more than once, every visible occurrence shows the same hint and copies the same text.

## Jump to a Herdr pane or tab

Herdr pane ids (`w2D:p25`) and tab ids (`w2D:tF`) get hints. They show up in `herdr` CLI output,
agent replies, and logs. A lowercase hint copies the id. A <kbd>Shift</kbd> hint focuses that pane
or tab, also in another tab or workspace, and does not run the open command. If the id is stale,
focus returns to the source tab.

Bare workspace ids such as `wV` are not hinted, because ordinary words match them too.

## Open action

Type a hint in lowercase to copy the match. Type it with <kbd>Shift</kbd> to run the open command
instead. One uppercase character is enough for a two-character hint. Herdr ids are the exception:
see [Jump to a Herdr pane or tab](#jump-to-a-herdr-pane-or-tab).

Type <kbd>'</kbd> and then the hint to run the open command for a review. `'` is not in the hint
alphabet, so it works only as the first key. A review needs a configured command: with none, the
picker shows an error.

With no command configured, the match goes to the system URL opener - `open` on macOS, `xdg-open`
on Linux - from Herdr's working directory, so relative paths do not resolve against the source pane.
To run your own, set it in the plugin config file:

```toml
[open]
command = ["bash", "/absolute/path/to/open-handler"]
```

The command receives the match on stdin, runs with its working directory set to the source pane's
cwd, and gets `HERDR_PLUCK_PANE_ID`, `HERDR_PLUCK_TAB_ID`, and `HERDR_PLUCK_ACTION` in its
environment. `HERDR_PLUCK_ACTION` is `open` for an uppercase hint and `review` for a `'` prefix.

Under `pluck-all`, one hint covers every occurrence of the same text. If two panes show that text,
the first pane in reading order supplies the cwd and the pane id.

It runs before the picker's temporary tab is torn down, and the picker waits for it, so a non-zero
exit is reported as an error. The error message is the stderr of the command. Two consequences for
handlers:

- A handler that creates a pane must name the source pane, as in
  `herdr pane split --pane "$HERDR_PLUCK_PANE_ID"`. A pane created in the focused tab lands in the
  temporary picker tab and disappears with it.
- The picker overlay stays on screen until the command returns. A handler still running after 5
  seconds is killed, silently.

## Releasing binaries

Tag releases as `vX.Y.Z`. GitHub Actions validates the crate, builds release archives, and uploads platform binaries to the matching GitHub Release.

## Troubleshooting

If invoking the action does nothing useful, check that the plugin is linked and the installed binary exists:

```bash
herdr plugin link .
ls -l ./bin/herdr-pluck
herdr plugin action list --plugin rmarganti.herdr-pluck
```

If no release asset matches the plugin version, make sure Rust/Cargo is available for the local fallback build. Set `HERDR_PLUCK_BUILD_FROM_SOURCE=1` to skip the release download and build the checked-out source explicitly.

> [!NOTE]
> In this fork the source build is the only path, so Rust/Cargo is a hard requirement, not a
> fallback.

A failure shows a Herdr toast. The full error goes to `$XDG_STATE_HOME/herdr-pluck/pluck.log`,
which is `~/.local/state/herdr-pluck/pluck.log` by default. Each entry has the time, the
`herdr-pluck` arguments, and the error.

If copying fails, install one of the supported clipboard tools for your platform and try again.
