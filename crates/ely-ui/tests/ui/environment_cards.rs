//! 1188 EnvironmentCards: generated from compose; renders and answers its checks.

use ely_devtools::{environment_cards};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(environment_cards().names(vec!["Staging".into(), "Prod".into()]).versions(vec!["v1".into(), "v2".into()]).times(vec!["1d".into(), "2h".into()]).health(vec![0, 1]).latency(vec![vec![80.0, 90.0], vec![120.0, 140.0]]).on_deploy(move |i: &u32| said.set(format!("deploy {i}").into())))))
}

#[test]
fn environment_cards_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DEPLOY >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deploy 1").unwrap(), "missing {}; on screen: {:?}", "text:said:deploy 1", app.screen().texts());
}
