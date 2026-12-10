//! 2254 QualityHold: generated from compose; renders and answers its checks.

use ely_industry::{quality_hold};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quality_hold().lots(vec!["L-0420".into(), "L-0421".into()]).reasons(vec!["Hardness low".into(), "Pending lab".into()]))))
}

#[test]
fn quality_hold_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
    assert!(app.screen().matches("text:Pending lab").unwrap(), "missing {}; on screen: {:?}", "text:Pending lab", app.screen().texts());
}
