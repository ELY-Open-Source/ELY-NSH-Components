//! 1395 TransitionPicker: generated from compose; renders and answers its checks.

use ely_video::{transition_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transition_picker().names(vec!["Cross dissolve".into(), "Dip to black".into()]).kinds(vec!["Dissolve".into(), "Dip".into()]).seconds(1.0).on_select(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn transition_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/dip to black/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
