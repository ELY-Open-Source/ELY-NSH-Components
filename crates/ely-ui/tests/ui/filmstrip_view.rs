//! 1435 FilmstripView: generated from compose; renders and answers its checks.

use ely_video::{filmstrip_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(filmstrip_view().pictures(vec!["a.png".into(), "b.png".into()]).names(vec!["Pier".into(), "Gulls".into()]).current(1))))
}

#[test]
fn filmstrip_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/2.2/").unwrap(), "missing {}; on screen: {:?}", "label:/2.2/", app.screen().texts());
}
