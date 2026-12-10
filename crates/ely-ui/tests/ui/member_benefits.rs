//! 2034 MemberBenefits: generated from compose; renders and answers its checks.

use ely_media::{member_benefits};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(member_benefits().benefits(vec!["Chat".into(), "Calls".into()]).tiers(vec![0, 2]).on_upgrade(move |t: &u32| said.set(format!("tier {t}").into())))))
}

#[test]
fn member_benefits_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Patron/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tier 2").unwrap(), "missing {}; on screen: {:?}", "text:said:tier 2", app.screen().texts());
}
