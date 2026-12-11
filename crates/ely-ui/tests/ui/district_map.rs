//! 2433 DistrictMap: generated from compose; renders and answers its checks.

use ely_gov::{district_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(district_map().districts(vec!["Old Town".into(), "Riverside".into()]).centres(vec![vec![1.0, 1.0], vec![4.0, 2.0]]).figures(vec![vec!["210k".into()], vec!["340k".into()]]).on_select(move |i: &u32| said.set(format!("district {i}").into())))))
}

#[test]
fn district_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^210k$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^210k$/i", app.screen().texts());
    app.press("text:/^Riverside$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^340k$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^340k$/i", app.screen().texts());
    assert!(app.screen().matches("text:said:district 1").unwrap(), "missing {}; on screen: {:?}", "text:said:district 1", app.screen().texts());
}
