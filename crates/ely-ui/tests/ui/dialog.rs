//! 0181 Dialog: shown while open, closed by Escape and by the backdrop.

use ely_nsh_base::{button, dialog};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let open = signal(false);
    let closed = signal(0);
    view()
        .child(button().label("open").on_press(move || open.set(true)))
        .child(text(move || format!("closed:{}", closed.get())))
        .child(dialog().open(move || open.get()).title("delete record").on_close(move || {
            open.set(false);
            closed.update(|n| *n += 1);
        }).child(text("body")))
}

#[test]
fn it_shows_its_title_and_body_while_open() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.shows("body"));
    app.press("OPEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("DELETE RECORD") && app.shows("body"), "{:?}", app.screen().texts());
}

#[test]
fn escape_asks_it_to_close() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press("OPEN").unwrap();
    assert!(app.settle());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("closed:1") && !app.shows("body"), "{:?}", app.screen().texts());
}
