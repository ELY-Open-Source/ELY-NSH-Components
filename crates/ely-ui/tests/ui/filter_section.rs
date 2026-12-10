//! 1313 FilterSection: generated from compose; renders and answers its checks.

use ely_audio::{filter_section};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(filter_section().types(vec!["LP".into(), "HP".into(), "BP".into(), "Notch".into()]).values(vec![0.5, 0.3]).on_track(move |v: &bool| said.set(format!("track {v}").into())))))
}

#[test]
fn filter_section_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Key tracking").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track true").unwrap(), "missing {}; on screen: {:?}", "text:said:track true", app.screen().texts());
}
