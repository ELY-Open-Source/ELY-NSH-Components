//! 2445 BuildingInfo: generated from compose; renders and answers its checks.

use ely_gov::{building_info};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(building_info().name("Harbor Tower").address("8 Quay St").facts(vec!["32".into()]).records(vec!["City Estates Ltd".into(), "Fire check passed".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn building_info_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Harbor Tower$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Harbor Tower$/i", app.screen().texts());
    app.press("text:INSPECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 1", app.screen().texts());
}
