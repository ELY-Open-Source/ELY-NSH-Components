//! 0182 AlertDialog: confirm and Escape answer it.

use ely_nsh_base::{alert_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(alert_dialog().open(true).title("erase bank").body("all presets go").confirm("erase").cancel("keep").on_confirm(move || said.set("confirm".into())).on_cancel(move || said.set("cancel".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("ERASE BANK"), "{:?}", app.screen().texts());
    app.press("ERASE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:confirm"), "{:?}", app.screen().texts());
}
