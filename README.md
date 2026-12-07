# Amberburrow

A digging arcade game for Linux, written in Rust. All graphics are drawn by code
and all sound is synthesised at start-up.

    cargo test --release                 # rules and bot playthroughs
    cargo build --release                # needs libasound2-dev
    target/release/amberburrow --demo 5  # the game plays depth 5 by itself

- `src/sim.rs`: rules, levels, creatures, water (no graphics)
- `src/draw.rs`: terrain shader and sprites
- `src/main.rs`: screens and input
- `src/audio.rs`, `src/i18n.rs`, `src/save.rs`

Packaging: copy the release binary to `dist/`, then run `snapcraft pack`.

The genre is an old one; the code, art, music, characters, levels and name are original.
