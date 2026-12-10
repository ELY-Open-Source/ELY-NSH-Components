//! 1534 PresenceIndicator: generated from compose; renders and answers its checks.

use ely_home::{presence_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(presence_indicator().names(vec!["Ana".into(), "Ben".into()]).statuses(vec![0, 3]))))
}

#[test]
fn presence_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1/").unwrap(), "missing {}; on screen: {:?}", "text:/1/", app.screen().texts());
}
