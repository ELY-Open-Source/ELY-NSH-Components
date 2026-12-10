//! 1952 LocationSharingSettings: generated from compose; renders and answers its checks.

use ely_social::{location_sharing_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(location_sharing_settings().people(vec!["Theo".into()]).until(vec!["18:00".into()]).on_stop(move |i: &u32| said.set(format!("stop {i}").into())))))
}

#[test]
fn location_sharing_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:STOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop 0").unwrap(), "missing {}; on screen: {:?}", "text:said:stop 0", app.screen().texts());
}
