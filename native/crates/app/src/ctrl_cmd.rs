//! neronmoon: `ctrlCmd` of VS Code's mouse gestures (go to definition, multi-cursor, links): Cmd on macOS, Ctrl
//! elsewhere. The port read `Modifiers::platform` (Cmd) on every OS, which is Super on Linux.

use gpui::Modifiers;

/// The `ctrlCmd` modifier is held.
pub fn ctrl_cmd(modifiers: &Modifiers) -> bool {
    if cfg!(target_os = "macos") { modifiers.platform } else { modifiers.control }
}

/// The modifier that is neither `ctrlCmd` nor Alt nor Shift: Ctrl on macOS, Super elsewhere.
pub fn other_modifier(modifiers: &Modifiers) -> bool {
    if cfg!(target_os = "macos") { modifiers.control } else { modifiers.platform }
}
