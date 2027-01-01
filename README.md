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

| Key                     | Action                              |
| ----------------------- | ----------------------------------- |
| `Up`, `W` or `Space`    | Main engine                         |
| `Left` `Right`, `A` `D` | Turn                                |
| `Down` or `S`           | Level out                           |
| `H`                     | Minimize or restore the instruments |
| `Esc` or `P`            | Pause                               |
| `O`                     | Options, on the start page          |
| `Q`                     | Back to the start page, when paused |

The options page has a setting for rotation momentum, which keeps the lander
turning until you turn it the other way, and one for the gravity. The settings
last until you close the game.

Build the browser version into `web/dist`. It needs `wasm-bindgen` in the
version that `Cargo.lock` names, and Python to make the models smaller:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
pip install numpy pillow
web/build.sh
```

Serve `web/dist` with any web server, or publish its files as an artifact. On a
touch screen the page shows buttons to fly with. Add `#touch` to the address to
get them on a computer as well.

Run the tests, which include an autopilot that completes a sector:

```bash
cargo test
```

Render a scene to image files, to check how a change looks:

```bash
cargo run --release --example capture -- landing shots
```
