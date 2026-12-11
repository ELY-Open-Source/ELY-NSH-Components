//! 2449 ConstructionSites: generated from compose; renders and answers its checks.

use ely_gov::{construction_sites};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(construction_sites().sites(vec!["Metro Line 9".into()]).starts(vec![1]).durations(vec![90]).today(30).notices(vec!["Dust over limit".into()]).places(vec!["Metro Line 9".into()]).on_notice(move |i: &u32| said.set(format!("notice {i}").into())))))
}

#[test]
fn construction_sites_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Dust over limit$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:notice 0").unwrap(), "missing {}; on screen: {:?}", "text:said:notice 0", app.screen().texts());
}
