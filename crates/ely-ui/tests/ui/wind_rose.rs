//! 2326 WindRose: generated from compose; renders and answers its checks.

use ely_energy::{wind_rose};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wind_rose().bands(vec!["0–5".into()]).values(vec![vec![4.0, 6.0, 9.0, 3.0, 2.0, 5.0, 12.0, 7.0]]).prevailing("WSW"))))
}

#[test]
fn wind_rose_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WSW").unwrap(), "missing {}; on screen: {:?}", "text:WSW", app.screen().texts());
}
