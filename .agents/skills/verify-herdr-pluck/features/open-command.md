# Run the open command

The user invokes **Pluck visible token** and types a hint in uppercase, or types `'` and then the
hint. Pluck runs the `[open]` command with the match on stdin, closes the picker tab, and leaves the
clipboard untouched. `HERDR_PLUCK_ACTION` is `open` for an uppercase hint and `review` for a
`'` prefix.

## Sub-features

- `open-uppercase` runs the open command with `HERDR_PLUCK_ACTION=open`.
- `open-review` runs the open command with `HERDR_PLUCK_ACTION=review`.
- `open-no-clipboard` leaves the clipboard unchanged.

## How to get to it (user POV)

- A keybinding bound to `rmarganti.herdr-pluck.pluck` or `rmarganti.herdr-pluck.pluck-all`, then
  an uppercase hint, or `'` and a hint.

## Driving it with pluck-verify

Preconditions:

- Baseline from the [index](./README.md). The fixture `[open]` command is the
  `pluck-open-command` shim, which records `<action> <match>` lines.

- **Review a path.** Run `$V seed tokens.txt`, `$V invoke pluck`, and `$V select "'" d`.
  `open-command: review src/picker/session.rs`, `clipboard: <untouched>`, and `focused:` is the
  source pane.
- **Open a URL.** Run `$V invoke pluck` and `$V select A`.
  `open-command: open https://example.com/docs/getting-started` and `clipboard: <untouched>`.

## Gotchas

- Quote the `'` key for the shell: `$V select "'" d`.
- `capture/open-command` is cleared at each `invoke`, so each drive shows only its own line.
