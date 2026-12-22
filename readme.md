# cs2cheatpastehere

Patched **deadlocked** (CS2 external, Linux) with:

- Triggerbot **Always** mode (no hotkey)
- RageNova-style fire (short click + cooldown)
- Cleaner triggerbot UI (hotkey hidden on Always)

The full tree is large (radar assets, etc.). Easiest way to put **everything** on this repo from your machine:

## Option A — use the full zip (recommended)

1. Download `deadlocked-full-triggerbot.zip` from the chat / artifacts.
2. On your Linux box:

```bash
cd ~
rm -rf cs2cheatpastehere deadlocked
unzip -o /path/to/deadlocked-full-triggerbot.zip
mv deadlocked cs2cheatpastehere
cd cs2cheatpastehere

git init
git remote add origin https://github.com/aiuser110000/cs2cheatpastehere.git
git add -A
git commit -m "full deadlocked with Always triggerbot"
git branch -M main
git push -u origin main --force
```

## Option B — clone this repo after you pushed

```bash
git clone https://github.com/aiuser110000/cs2cheatpastehere.git
cd cs2cheatpastehere
rm -f ~/.config/deadlocked/*.toml
cargo run --release --bin deadlocked
```

CS2 must be running until the menu shows **Working**.

### Triggerbot defaults
- Mode: Always
- Delay: 20–40 ms
- Hold: 25 ms
- Flash / scope / velocity checks: off
