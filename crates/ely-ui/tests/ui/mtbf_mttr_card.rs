//! 2219 MtbfMttrCard: generated from compose; renders and answers its checks.

use ely_industry::{mtbf_mttr_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mtbf_mttr_card().mtbf(412.0).mttr(3.4).mtbf_trend(vec![380.0, 412.0]).mttr_trend(vec![4.0, 3.4]).period("30 d"))))
}

#[test]
fn mtbf_mttr_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/412/").unwrap(), "missing {}; on screen: {:?}", "text:/412/", app.screen().texts());
    assert!(app.screen().matches("text:/3\\.4/").unwrap(), "missing {}; on screen: {:?}", "text:/3\\.4/", app.screen().texts());
}
