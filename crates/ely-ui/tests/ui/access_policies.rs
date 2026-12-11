//! 2630 AccessPolicies: generated from compose; renders and answers its checks.

use ely_ai::{AccessPoliciesEvent, access_policies};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(access_policies().roles(vec!["Admin".into(), "Viewer".into()]).members(vec!["2".into(), "14".into()]).permissions(vec!["Deploy".into()]).granted(vec![vec!["Deploy".into()], vec![]]).on_save(move |e: &AccessPoliciesEvent| { let AccessPoliciesEvent::Save(r, p) = e; said.set(format!("save {r} {}", p.len()).into()) }))))
}

#[test]
fn access_policies_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE POLICY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 0 1", app.screen().texts());
}
