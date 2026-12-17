# Roadmap

Each phase ends with something that works and teaches a few core concepts.
Finish a phase before starting the next. Tick items off as you go.

Phases 1 to 4 are the core: a tmux-like tool that keeps sessions alive.
Phases 5 to 7 make it pleasant at the desk. Phases 8 to 11 take it to other
devices.

---

## Phase 0: Ground work

**Learn:** Cargo workspaces, crates, `Result` and `?`, basic error handling.

- [ ] Work through the Rust Book chapters 1–10 (ownership, structs, enums, errors).
- [ ] Create a Cargo workspace with `tambat-core`, `tambatd` and `tambat` crates.
- [ ] Set up `cargo fmt`, `cargo clippy` and a first test.
- [ ] `git init` and push to a public GitHub repo.

**Done when:** `cargo build` builds all three crates and `cargo test` passes.

---

## Phase 1: One program in a PTY

**Learn:** what a PTY is, ConPTY on Windows, child processes, threads, reading
and writing byte streams.

- [ ] Spawn a shell inside a PTY with `portable-pty`.
- [ ] Copy your keyboard input into it and its output to your screen.
- [ ] Put your own terminal in raw mode with `crossterm` so keys go through unchanged.
- [ ] Pass terminal resizes through to the PTY.

**Done when:** `tambat` opens a working shell inside your terminal, and
`vim` or `claude` runs correctly in it.

---

## Phase 2: The daemon keeps it alive

**Learn:** `tokio` async, client/server design, local IPC (named pipes or
localhost TCP), designing a protocol, `serde`.

- [ ] Move the PTY into a long-running `tambatd` process.
- [ ] Define the protocol: request and response types in `tambat-core`.
- [ ] CLI commands: `tambat new`, `tambat ls`, `tambat kill <id>`.
- [ ] The CLI starts the daemon automatically if it isn't running.

**Done when:** you start a session, close the terminal window, open a new one,
and `tambat ls` still shows the session running.

---

## Phase 3: Remember the screen

**Learn:** ANSI escape codes, terminal state, scrollback, ring buffers.

- [ ] Feed each session's output through a terminal parser (`vt100` crate).
- [ ] Keep the current screen plus a limited scrollback per session.
- [ ] `tambat read <id>`: print the session's screen and recent history as plain text.
- [ ] `tambat send <id> "text"`: type text and press Enter.

**Done when:** you can check on a running Claude session and answer it
without attaching.

---

## Phase 4: Attach and detach

**Learn:** streaming over a connection, redrawing a screen from a snapshot,
key handling, several clients on one session.

- [ ] `tambat attach <id>`: draw the current screen, then stream live.
- [ ] A detach key (e.g. `Ctrl+\`) leaves the session running.
- [ ] Two clients attached at once; decide how terminal size is shared.
- [ ] A session ending notifies attached clients cleanly.

**Done when:** you work in a session, detach, reattach from another terminal
and everything is exactly as you left it.

> **Milestone: core complete.** At this point tambat replaces tmux or
> `hc attach` for your own use. Use it daily from here on.

---

## Phase 5: Agent status

**Learn:** environment variables, Claude Code hooks, event broadcasting
(`tokio::sync::broadcast`).

- [ ] Give every session a `TAMBAT_SESSION` environment variable.
- [ ] `tambat status working|blocked|done|idle` reports the caller's state.
- [ ] Configure Claude Code hooks to call it.
- [ ] `tambat ls` shows status; `tambat events` streams changes live.

**Done when:** `tambat ls` shows which Claude session is waiting for you,
without reading any screen.

---

## Phase 6: The TUI

**Learn:** `ratatui`, layout, rendering a terminal screen inside a widget,
input focus.

- [ ] `tambat ui`: session list on the left with status markers.
- [ ] The selected session's live screen on the right.
- [ ] Keys to switch sessions, create, rename and kill.

**Done when:** you can run a whole working day inside `tambat ui`.

---

## Phase 7: Survive restarts

**Learn:** serialising state to disk, process lifetimes, recovery.

- [ ] Save session metadata (name, folder, command) to disk.
- [ ] After a daemon or machine restart, offer to reopen sessions in their old folders.
- [ ] Logs to a file, with a `tambat doctor` command for troubleshooting.

**Done when:** a reboot loses running programs but not your organised sessions.

---

## Phase 8: The remote API

**Learn:** `axum`, WebSockets, binding to a specific network interface,
authentication, versioning a protocol.

- [ ] A WebSocket endpoint that lists sessions, streams events and output.
- [ ] Compose mode: send a whole message to a session.
- [ ] Bind only to the Tailscale address; refuse everything else.
- [ ] Check the caller's Tailscale identity behind `tailscale serve`.

**Done when:** a small test client on your phone's network can list sessions
and send a message, and nothing outside your Tailscale network can connect.

---

## Phase 9: The phone client

**Learn:** a little HTML/JS, `xterm.js`, PWAs (installable web apps).

- [ ] The daemon serves a web page.
- [ ] Session list with status dots.
- [ ] Read-only live view of a session, scrolled locally on the phone.
- [ ] A compose box: type on the phone, send in one go.
- [ ] One-tap buttons for common answers (yes, no, continue).
- [ ] Installable to the home screen.

**Done when:** replying to Claude from your phone feels instant.

---

## Phase 10: App previews

**Learn:** finding a process's child processes and listening ports on
Windows, driving `tailscale serve`.

- [ ] Detect ports opened by each session's processes.
- [ ] Publish them over Tailscale on request.
- [ ] Show "Open on this device" links in the TUI and phone client.

**Done when:** you start `npm run dev` in a session and open the real app on
your phone with one tap.

---

## Phase 11: Notifications and polish

**Learn:** push notifications (ntfy or Web Push), packaging, releases.

- [ ] Push a notification when a session becomes blocked or done.
- [ ] Config file (`tambat.toml`) for keys, names and notification settings.
- [ ] Release builds for Windows, then Linux and macOS.
- [ ] A good README with screenshots.

**Done when:** you leave your desk and your phone tells you when Claude needs you.

---

## Later ideas

- Sessions on other machines (a daemon per machine, one client view).
- Split views inside a session.
- Session recording and replay.
- A native mobile app, if the web client isn't enough.
