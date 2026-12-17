# Beyond the Wyrmwood

![Clippy](https://github.com/meringu/beyond-the-wyrmwood/actions/workflows/clippy_check.yml/badge.svg)

A turn-based RPG for phones and desktop browsers. You grow up in Hearthvale, the most ordinary fantasy village there has
ever been, and you are told never to go past the Wyrmwood.

Play it at https://beyond-the-wyrmwood.henare.dev

A game by Henry, based on a story by Alex, with music by Logan. Pictures made with [PixelLab](https://www.pixellab.ai),
built with [Bevy](https://bevy.org).

## Docs

| | |
|---|---|
| [docs/story.md](docs/story.md) | The world, the people, what happens in each area, and the facts every line must agree with (**spoilers**) |
| [docs/game-design.md](docs/game-design.md) | How it plays: the phone, walking and tapping, fights, levels, foes, and why |
| [docs/art.md](docs/art.md) | The palette, sizes, how the pictures and maps are made, and the list to check them against |
| [docs/architecture.md](docs/architecture.md) | How the code is laid out, the decisions behind it, and how it is tested |

## Development

You need [Rust](https://rustup.rs/), and [Trunk](https://trunkrs.dev/) for the web build.

```
cargo run                          # play it in a window
trunk serve                        # play it in a browser, rebuilt on every change
cargo test                         # plays the whole story too, in under a minute
cargo clippy --all-targets -- -D warnings
python3 tools/art/make.py          # redraw every picture and map from art/ (needs Pillow)
```

Every push to `main` is checked by CI and published to the site.
