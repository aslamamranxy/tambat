# Roadmap

Each milestone ends with something you can use.

- **Core (1–4):** a tmux-like tool that keeps sessions alive.
- **Desk (5–7):** agent status, a TUI, and sessions that survive restarts.
- **Anywhere (8–11):** reach your sessions from your phone and other devices.

---

## 0. Project setup ✅

- [x] Cargo workspace: `tambat-core` (library), `tambatd` (daemon), `tambat` (CLI).
- [x] Formatting, linting and tests in place.

---

## 1. A shell in a PTY

- [ ] Run a shell inside a pseudo-terminal (ConPTY on Windows).
- [ ] Forward keyboard input to it and its output to the screen.
- [ ] Raw mode, so every key reaches the program unchanged.
- [ ] Pass terminal resizes through.

**Done when:** `tambat` opens a working shell, and `vim` or `claude` runs
correctly in it.

---

## 2. Sessions outlive the terminal

- [ ] `tambatd` daemon owns the sessions.
- [ ] Local protocol between the CLI and the daemon.
- [ ] `tambat new`, `tambat ls`, `tambat kill <id>`.
- [ ] The CLI starts the daemon automatically.

**Done when:** you close the terminal window, open a new one, and
`tambat ls` still shows the session running.

---

## 3. Read and send without attaching

- [ ] Keep each session's current screen and recent scrollback.
- [ ] `tambat read <id>`: print the screen and history as plain text.
- [ ] `tambat send <id> "text"`: type a message and press Enter.

**Done when:** you can check on a running Claude session and answer it
without attaching.

---

## 4. Attach and detach

- [ ] `tambat attach <id>`: draw the current screen, then stream live.
- [ ] A detach key (e.g. `Ctrl+\`) leaves the session running.
- [ ] Several clients on one session, with a clear rule for terminal size.
- [ ] Clients are told cleanly when a session ends.

**Done when:** you detach, reattach from another terminal, and everything is
exactly as you left it.

> **Milestone: core complete.** tambat replaces tmux for daily use.

---

## 5. Agent status

- [ ] Every session gets a `TAMBAT_SESSION` environment variable.
- [ ] `tambat status working|blocked|done|idle` reports the caller's state.
- [ ] Claude Code hooks call it.
- [ ] `tambat ls` shows status; `tambat events` streams changes live.

**Done when:** `tambat ls` shows which Claude session is waiting for you.

---

## 6. TUI

- [ ] `tambat ui`: session list with status markers.
- [ ] Live view of the selected session.
- [ ] Keys to switch, create, rename and kill sessions.

**Done when:** a whole working day fits inside `tambat ui`.

---

## 7. Survive restarts

- [ ] Save session metadata (name, folder, command) to disk.
- [ ] After a restart, offer to reopen sessions in their old folders.
- [ ] Log file and a `tambat doctor` command.

**Done when:** a reboot loses running programs but not your organised sessions.

---

## 8. Remote API

- [ ] WebSocket endpoint: list sessions, stream events and output.
- [ ] Compose mode: send a whole message to a session.
- [ ] Listen only on the Tailscale address.
- [ ] Check the caller's Tailscale identity.

**Done when:** a device on your tailnet can list sessions and send a message,
and nothing outside it can connect.

---

## 9. Phone client

- [ ] Web page served by the daemon, installable to the home screen.
- [ ] Session list with status.
- [ ] Live, read-only session view that scrolls locally.
- [ ] Compose box: type on the phone, send in one go.
- [ ] One-tap replies (yes, no, continue).

**Done when:** replying to Claude from your phone feels instant.

---

## 10. App previews

- [ ] Detect ports opened by a session's processes.
- [ ] Publish them over Tailscale on request.
- [ ] "Open on this device" links in the TUI and phone client.

**Done when:** you start `npm run dev` and open the real app on your phone
with one tap.

---

## 11. Notifications and release

- [ ] Push notification when a session is blocked or done.
- [ ] `tambat.toml` config file.
- [ ] Release builds for Windows, then Linux and macOS.

**Done when:** you leave your desk and your phone tells you when Claude
needs you.

---

## Later

- Sessions on several machines in one view.
- Split views.
- Session recording and replay.
- Native mobile app, if the web client isn't enough.
