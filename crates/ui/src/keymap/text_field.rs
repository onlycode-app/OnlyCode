use gpui::{KeyBinding, NoAction};

use super::TEXT_FIELD_CONTEXT;
use crate::{
    menu::{CommitChanges, Copy, Paste},
    text_field::{Cut, Erase, Go, SelectAll, Submit, text::Place},
};

macro_rules! moves {
    ($($key:literal => $place:ident),* $(,)?) => {
        [$((concat!("shift-", $key), $key, Place::$place)),*]
    };
}

const FIELD: Option<&str> = Some(TEXT_FIELD_CONTEXT);

#[cfg(target_os = "macos")]
const MOVES: [(&str, &str, Place); 10] = moves![
    "left" => Previous,
    "right" => Next,
    "home" => Start,
    "end" => End,
    "cmd-left" => Start,
    "cmd-right" => End,
    "up" => Above,
    "down" => Below,
    "alt-left" => PreviousWord,
    "alt-right" => NextWord,
];
#[cfg(not(target_os = "macos"))]
const MOVES: [(&str, &str, Place); 8] = moves![
    "left" => Previous,
    "right" => Next,
    "home" => Start,
    "end" => End,
    "up" => Above,
    "down" => Below,
    "ctrl-left" => PreviousWord,
    "ctrl-right" => NextWord,
];

#[cfg(target_os = "macos")]
const ERASES: [(&str, Place); 5] = [
    ("backspace", Place::Previous),
    ("delete", Place::Next),
    ("cmd-backspace", Place::Start),
    ("alt-backspace", Place::PreviousWord),
    ("alt-delete", Place::NextWord),
];
#[cfg(not(target_os = "macos"))]
const ERASES: [(&str, Place); 4] = [
    ("backspace", Place::Previous),
    ("delete", Place::Next),
    ("ctrl-backspace", Place::PreviousWord),
    ("ctrl-delete", Place::NextWord),
];

pub fn keys() -> Vec<KeyBinding> {
    let moves = MOVES.into_iter().flat_map(|(selecting, key, place)| {
        [
            KeyBinding::new(key, go(place, false), FIELD),
            KeyBinding::new(selecting, go(place, true), FIELD),
        ]
    });
    let erases = ERASES.map(|(key, place)| KeyBinding::new(key, Erase(place), FIELD));
    let others = [
        KeyBinding::new("enter", Submit, FIELD),
        KeyBinding::new(main!("enter"), CommitChanges, FIELD),
        KeyBinding::new(main!("z"), NoAction, FIELD),
        KeyBinding::new(main!("a"), SelectAll, FIELD),
        KeyBinding::new(main!("c"), Copy, FIELD),
        KeyBinding::new(main!("x"), Cut, FIELD),
        KeyBinding::new(main!("v"), Paste, FIELD),
    ];
    moves.chain(erases).chain(others).collect()
}

fn go(place: Place, selects: bool) -> Go {
    Go { place, selects }
}
