#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rune::tok::{self, type_};
use rune::{AppSpec, Cx, El, col, text};

#[derive(Default)]
struct State;

fn view(_state: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let label = text("Hello, Fastforge + Rune!").font(type_::TITLE).color(t.text);
    col().w_full().h_full().center().fill(t.bg).child(label)
}

fn main() {
    rune::run(AppSpec::new(
        "Quickstart Rune",
        (480.0, 320.0),
        State::default,
        view,
    ));
}
