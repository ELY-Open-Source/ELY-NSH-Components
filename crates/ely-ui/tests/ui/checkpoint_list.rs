//! 2498 CheckpointList: generated from compose; renders and answers its checks.

use ely_gov::{checkpoint_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(checkpoint_list().checkpoints(vec!["North toll".into(), "Bridge east".into()]).roads(vec!["G4".into(), "Ring Rd".into()]).open(vec![0]).checked(vec![320, 0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn checkpoint_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/^North toll$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^North toll$/i", app.screen().texts());
    app.press("text:/^Bridge east$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
