//! 1803 TravelerDetails: generated from compose; renders and answers its checks.

use ely_travel::{traveler_details};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traveler_details().value(vec!["Mira".into(), "Patel".into(), "123456789".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {}", v.join(" ")).into())))))
}

#[test]
fn traveler_details_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE DETAILS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Mira Patel 123456789").unwrap(), "missing {}; on screen: {:?}", "text:said:save Mira Patel 123456789", app.screen().texts());
}
