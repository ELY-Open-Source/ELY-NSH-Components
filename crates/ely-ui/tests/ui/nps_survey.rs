//! 1144 NpsSurvey: generated from compose; renders and answers its checks.

use ely_saas::{nps_survey};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(nps_survey().product("Acme").on_dismiss(move || said.set("later".into())))))
}

#[test]
fn nps_survey_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ASK LATER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:later").unwrap(), "missing {}; on screen: {:?}", "text:said:later", app.screen().texts());
}
