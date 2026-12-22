use std::time::{Duration, Instant};

// NOTE: This is the patched check_hotkey region.
// If full mod.rs is already in your tree, only ensure this function has Always:
//
// fn check_hotkey(input: &Input, mode: KeyMode, key: KeyCode, active: &mut bool) -> bool {
//     match mode {
//         KeyMode::Hold => input.is_key_pressed(key),
//         KeyMode::Toggle => {
//             if input.key_just_pressed(key) {
//                 *active = !*active;
//             }
//             *active
//         }
//         KeyMode::Always => true,
//     }
// }

// Full file is large; use the zip or patch the Always arm into your existing mod.rs.
// Placeholder to keep path present on GitHub.
pub const ALWAYS_PATCH: &str = "KeyMode::Always => true";
