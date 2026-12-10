//! 2294 GoldenBatch: generated from compose; renders and answers its checks.

use ely_industry::{golden_batch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(golden_batch().batch("B-24117").golden(vec![1.0, 1.0]).current(vec![0.9, 1.1]).progress(55.0).score(93))))
}

#[test]
fn golden_batch_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:B-24117").unwrap(), "missing {}; on screen: {:?}", "text:B-24117", app.screen().texts());
    assert!(app.screen().matches("text:/93/").unwrap(), "missing {}; on screen: {:?}", "text:/93/", app.screen().texts());
}
