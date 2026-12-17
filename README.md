# tambat

> *tambat* (Malay): to moor, to tie a boat up safely.
> Your sessions stay moored on your machine. You come and go from any device.

tambat is a small terminal session manager written in Rust. It keeps your
shells and coding agents (Claude Code and friends) running on one machine,
and lets you check on them, talk to them and test what they build from any
of your devices, without lag and without screen sharing.

**Status:** planning. Nothing works yet. See [ROADMAP.md](ROADMAP.md).

## Why

Tools like tmux, Zellij and Herdr keep sessions alive, and SSH gets you to
them from elsewhere. But reaching them from a phone over SSH means *screen
mirroring*: every keypress travels to the machine and back before it shows
up, so typing feels laggy, and both screens fight over size and scroll.

tambat aims to stay as simple as a terminal multiplexer while being built
for many devices from the start.

## Principles

1. **Simple.** One daemon, one CLI, one small TUI. No desktop platform.
2. **Many sessions.** Run several shells and agents side by side, and see at a
   glance which ones need you.
3. **Messages, not keystrokes.** Remote clients type locally and send finished
   messages. The network is never inside the typing loop.
4. **Text, not pixels.** Stream terminal output as text and let each device
   draw it. Never send video of a screen.
5. **Private by default.** Reachable only over your own private network
   (Tailscale). Never exposed to the public internet.
6. **Real apps on real devices.** When a session starts a dev server, open the
   actual app on your phone, not a picture of it.

## Non-goals

- Replacing your terminal emulator.
- Remote desktop or screen sharing.
- Running agents in the cloud. Sessions live on your machine.
- Being its own AI agent. tambat runs agents; it isn't one.

## Docs

- [ROADMAP.md](ROADMAP.md): what to build, in order, and what each step teaches.
- [docs/architecture.md](docs/architecture.md): how the pieces fit together.
