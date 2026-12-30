# Lander

A lunar cargo game in the spirit of Gravitar, written in Rust with
[Bevy](https://bevy.org) and [Rapier](https://rapier.rs). Fly a lander over
rugged terrain, set it down next to a crate, and bring the cargo back to base
for points. The look follows the photographs of Apollo 11.

## Installation

Install [Rust](https://rustup.rs). On macOS and Windows that is all you need. On
Debian or Ubuntu, Bevy also needs a few system libraries:

```bash
sudo apt-get install pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

## Usage

Start the game. The first build compiles the whole engine and takes several
minutes; later builds are quick.

```bash
cargo run --release
```

| Key                      | Action      |
| ------------------------ | ----------- |
| `Up`, `W` or `Space`     | Main engine |
| `Left` `Right`, `A` `D`  | Turn        |
| `Down` or `S`            | Level out   |
| `Esc` or `P`             | Pause       |

Run the tests, which include an autopilot that completes a sector:

```bash
cargo test
```

Render a scene to image files, to check how a change looks:

```bash
cargo run --release --example capture -- landing shots
```
