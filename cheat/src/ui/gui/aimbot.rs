// Patched aimbot UI: Mode first, hide triggerbot hotkey when mode == Always.
// Overlay this file from the full zip if your tree already has the rest of the GUI.
// Key condition used:
// if self.weapon_config().triggerbot.mode != crate::config::aim::KeyMode::Always {
//     keybind(... triggerbot_hotkey ...)
// }
pub const UI_ALWAYS_NOTE: &str = "hide hotkey when Always";
