//! 1212 UptimeBars: generated from compose; renders and answers its checks.

use ely_devtools::{uptime_bars};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(uptime_bars().services(vec!["API".into()]).uptime(vec![vec![100.0, 99.0]]))))
}

#[test]
fn uptime_bars_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:API").unwrap(), "missing {}; on screen: {:?}", "text:API", app.screen().texts());
    assert!(app.screen().matches("text:/99.50/").unwrap(), "missing {}; on screen: {:?}", "text:/99.50/", app.screen().texts());
}
