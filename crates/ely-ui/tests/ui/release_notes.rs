//! 1176 ReleaseNotes: generated from compose; renders and answers its checks.

use ely_devtools::{release_notes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(release_notes().versions(vec!["v2.0".into(), "v1.9".into()]).dates(vec!["1 Dec".into(), "1 Nov".into()]).notes(vec!["Dark mode".into()]).kinds(vec![0]).assets(vec!["ely.zip".into()]).on_download(move |i: &u32| said.set(format!("get {i}").into())))))
}

#[test]
fn release_notes_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ELY.ZIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:get 0").unwrap(), "missing {}; on screen: {:?}", "text:said:get 0", app.screen().texts());
}
