//! 1325 ArpPattern: generated from compose; renders and answers its checks.

use ely_audio::{arp_pattern};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arp_pattern().modes(vec!["Up".into(), "Down".into(), "Up-down".into(), "Random".into()]).rates(vec!["1/8".into(), "1/16".into()]).values(vec![0.0, 1.0, 2.0, 0.5]))))
}

#[test]
fn arp_pattern_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/up-down/i").unwrap(), "missing {}; on screen: {:?}", "text:/up-down/i", app.screen().texts());
}
