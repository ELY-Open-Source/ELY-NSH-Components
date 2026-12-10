//! 1158 FeatureRequestBoard: generated from compose; renders and answers its checks.

use ely_saas::{feature_request_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(feature_request_board().titles(vec!["Dark mode".into(), "SAML".into()]).votes(vec![3, 40]).lanes(vec![0, 1]))))
}

#[test]
fn feature_request_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SAML (40)").unwrap(), "missing {}; on screen: {:?}", "text:SAML (40)", app.screen().texts());
}
