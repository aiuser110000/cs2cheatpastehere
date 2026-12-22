# deadlocked — Always triggerbot (patched)

Full deadlocked with:
- KeyMode::Always for triggerbot
- RageNova-style triggerbot (crosshair + cooldown fire)
- UI: Mode first, hotkey hidden when Always
- debug logs: `[trigger] FIRE ...`

## Clone & run (Linux)

```bash
cd ~
rm -rf cs2cheatpastehere
git clone https://github.com/aiuser110000/cs2cheatpastehere.git
cd cs2cheatpastehere

# if the repo only has the patched source files (not full assets),
# overlay them on a full clone of upstream:

# Option A — you already have the full project zip from chat:
# unzip deadlocked-full-triggerbot.zip
# then copy the files from THIS repo over the unzipped tree

# Option B — clone upstream then pull our patches
git clone https://github.com/avitran0/deadlocked.git ~/deadlocked-full
cd ~/deadlocked-full
# copy patched files from this repo:
cp ~/cs2cheatpastehere/cheat/src/config/aim.rs cheat/src/config/aim.rs
cp ~/cs2cheatpastehere/cheat/src/cs2/mod.rs cheat/src/cs2/mod.rs
cp ~/cs2cheatpastehere/cheat/src/cs2/features/triggerbot.rs cheat/src/cs2/features/triggerbot.rs
cp ~/cs2cheatpastehere/cheat/src/ui/gui/aimbot.rs cheat/src/ui/gui/aimbot.rs

rm -f ~/.config/deadlocked/*.toml
cargo run --release --bin deadlocked
```

## Settings
- Triggerbot Mode = **Always**
- Enable Triggerbot = on
- Delay low (e.g. 30-80)
- wipe config if old UI: `rm -f ~/.config/deadlocked/*.toml`
