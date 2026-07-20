# Deadlock Airstrafe Trainer

A browser-based strafe-jump trainer adapted for Deadlock (Source 2) air-strafing physics.

Forked from [zvxryb/strafe-jump-trainer](https://github.com/zvxryb/strafe-jump-trainer) — see Mike Lodato's original write-up: [Strafe Jump Trainer (2019)](https://zvxryb.github.io/arcade/2019/10/08/strafe-jump-trainer/).

## What changed from the original

- **Renamed** to Deadlock Airstrafe Trainer; removed Vanilla, Old-Timey, and Hybrid movement presets
- **Deadlock physics**: speed-gated two-regime air control (`citadel_aircontrol_speed_slow = 80 u/s` below 450 u/s, `citadel_aircontrol_speed_fast = 50 u/s` above), `sv_friction = 4`, `sv_airaccelerate = 10`
- **Hero presets**: Deadlock baseline (550 u/s placeholder), Haze (386 u/s), Celeste (307 u/s, −25% gravity, +44% air control, +10% air accel)
- **Simplified accel model**: acceleration is always `10 × max_speed × (1 + modifier%)` for both ground and air; explicit accel fields replaced with `+%` inputs
- **Air control and acceleration modifiers**: per-hero `Air Control %` and `Air Acceleration %` fields scale the hardcoded base air wishspeed caps and accel
- **Mouse sensitivity**: replaced range slider with DPI + cm/360 inputs

## Setup

Requires Rust with the `wasm32-unknown-unknown` target and `wasm-pack`.

```sh
# Install wasm target (once)
rustup target add wasm32-unknown-unknown

# Install wasm-pack (once)
cargo install wasm-pack

# Build WASM (run from repo root)
wasm-pack build --target no-modules

# Serve locally at http://127.0.0.1:8080
cd utils && cargo run --release
```

## Still to do

- **Air drag** — `citadel_air_drag_min = 0.2` exists in the cvar list but the exact formula is unconfirmed ("minimum air resistance" suggests 0.2 is a floor, not a constant). Currently disabled (set to 0) pending empirical testing or engine source.
- **Stamina** — Deadlock heroes have a stamina system that gates dashes and double jumps. Not yet modelled.
- **Double jump** — lateral impulse magnitude is unknown and not implemented.
- **Dashes** — require new player state (crouch flag, grace timer, stamina charge). Not yet implemented.
- **Tutorial** — original tutorial is Q3-style and references mechanics that don't apply to Deadlock. Hidden from the menu pending a rewrite.

## License

This is primarily licensed as GPLv3. Specific components may be other licenses (i.e. `src/gl_context.rs` is MIT).