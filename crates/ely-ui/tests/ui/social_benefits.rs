//! 2520 SocialBenefits: generated from compose; renders and answers its checks.

use ely_gov::{social_benefits};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(social_benefits().benefits(vec!["Housing aid".into(), "Child allowance".into()]).features(vec!["Amount".into()]).values(vec![vec!["800 a month".into(), "300 a month".into()]]).pick(1))))
}

#[test]
fn social_benefits_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^800 a month$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^800 a month$/i", app.screen().texts());
    assert!(app.screen().matches("text:BEST MATCH").unwrap(), "missing {}; on screen: {:?}", "text:BEST MATCH", app.screen().texts());
}
