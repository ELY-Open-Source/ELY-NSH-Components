//! 1307 MixSnapshot: generated from compose; renders and answers its checks.

use ely_audio::{mix_snapshot};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mix_snapshot().names(vec!["Rough".into(), "Vocal up".into()]).times(vec!["10:02".into(), "10:40".into()]).on_recall(move |i: &u32| said.set(format!("recall {i}").into())))))
}

#[test]
fn mix_snapshot_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/vocal up/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:recall 1").unwrap(), "missing {}; on screen: {:?}", "text:said:recall 1", app.screen().texts());
}
