//! 2444 NoiseMap: generated from compose; renders and answers its checks.

use ely_gov::{noise_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_map().sites(vec!["School".into(), "Market".into()]).levels(vec![48.0, 71.0]).history(vec![vec![40.0], vec![70.0]]).hours(vec!["08".into()]).limit(65.0).on_site(move |i: &u32| said.set(format!("site {i}").into())))))
}

#[test]
fn noise_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Market$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Market$/i", app.screen().texts());
    app.press("text:/^Market$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:site 1").unwrap(), "missing {}; on screen: {:?}", "text:said:site 1", app.screen().texts());
}
