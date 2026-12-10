//! 2202 BatchProgress: generated from compose; renders and answers its checks.

use ely_industry::{batch_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(batch_progress().batch("B-24-118").phases(vec!["Charge".into(), "Heat".into(), "Hold".into()]).phase(1).progress(42.0).minutes(37))))
}

#[test]
fn batch_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/B-24-118/").unwrap(), "missing {}; on screen: {:?}", "label:/B-24-118/", app.screen().texts());
    assert!(app.screen().matches("text:/37/").unwrap(), "missing {}; on screen: {:?}", "text:/37/", app.screen().texts());
}
