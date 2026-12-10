//! 1139 FeatureFlags: generated from compose; renders and answers its checks.

use ely_saas::{feature_flags};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(feature_flags().flags(vec!["New editor".into()]).envs(vec!["Prod".into(), "Staging".into()]).on(vec![vec![], vec![0]]).rollout(vec![25.0]).on_toggle(move |e: &ely_saas::FeatureFlagsEvent| { let ely_saas::FeatureFlagsEvent::Toggle(n, f, v) = e; said.set(format!("flag {n} {f} {v}").into()) }))))
}

#[test]
fn feature_flags_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:New editor").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flag 0 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:flag 0 0 true", app.screen().texts());
}
