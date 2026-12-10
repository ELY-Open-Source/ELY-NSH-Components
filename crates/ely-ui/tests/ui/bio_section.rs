//! 1884 BioSection: generated from compose; renders and answers its checks.

use ely_social::{bio_section};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bio_section().bio("Maps and tea").website("mara.example").on_open(move || said.set("open".into())))))
}

#[test]
fn bio_section_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/mara\\.example/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
