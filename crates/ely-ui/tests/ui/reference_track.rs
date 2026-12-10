//! 1308 ReferenceTrack: generated from compose; renders and answers its checks.

use ely_audio::{reference_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reference_track().references(vec!["Song A".into()]).peaks(vec![0.4, 0.9]).duration(180.0).gap(2.5).on_listen(move |i: &u32| said.set(format!("listen {i}").into())))))
}

#[test]
fn reference_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+2.5/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+2.5/", app.screen().texts());
    app.press("text:REFERENCE >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen 1").unwrap(), "missing {}; on screen: {:?}", "text:said:listen 1", app.screen().texts());
}
