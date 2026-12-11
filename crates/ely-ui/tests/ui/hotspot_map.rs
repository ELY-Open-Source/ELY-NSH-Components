//! 2504 HotspotMap: generated from compose; renders and answers its checks.

use ely_gov::{hotspot_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotspot_map().offences(vec!["Theft".into(), "Burglary".into()]).areas(vec!["Old Town".into()]).counts(vec![vec![4.0, 2.0, 3.0, 5.0, 8.0, 12.0, 9.0]]).on_offence(move |i: &u32| said.set(format!("offence {i}").into())))))
}

#[test]
fn hotspot_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Old Town$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Old Town$/i", app.screen().texts());
    app.press("text:/^Burglary$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:offence 1").unwrap(), "missing {}; on screen: {:?}", "text:said:offence 1", app.screen().texts());
}
