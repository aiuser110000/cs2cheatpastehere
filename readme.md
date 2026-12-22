# cs2cheatpastehere

Patched [deadlocked](https://github.com/avitran0/deadlocked) with:
- Triggerbot **Always** mode (no hotkey)
- RageNova-style fire loop (short click + cooldown)
- Cleaner triggerbot UI (hotkey hidden when Always)

## Pull & run

```bash
git clone https://github.com/aiuser110000/cs2cheatpastehere.git
cd cs2cheatpastehere
rm -f ~/.config/deadlocked/*.toml
cargo run --release --bin deadlocked
```

CS2 must be open until the menu shows **Working**.
