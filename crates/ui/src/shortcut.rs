use gpui::{Action, Keystroke, OperatingSystem, Window};

#[cfg(target_os = "macos")]
const SYSTEM: OperatingSystem = OperatingSystem::Mac;
#[cfg(target_os = "windows")]
const SYSTEM: OperatingSystem = OperatingSystem::Windows;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const SYSTEM: OperatingSystem = OperatingSystem::Linux;

pub fn describe(action: &dyn Action, window: &Window) -> Option<String> {
    let binding = window.highest_precedence_binding_for_action(action)?;
    let keys = binding.keystrokes().iter();
    Some(keys.map(|key| describe_key(key.inner())).collect())
}

fn describe_key(keystroke: &Keystroke) -> String {
    let text = keystroke.display(SYSTEM).to_string();
    let Some(modifiers) = text.strip_suffix(&keystroke.key) else {
        return text;
    };
    let (first, rest) = keystroke.key.split_at(1);
    format!("{modifiers}{}{rest}", first.to_uppercase())
}
