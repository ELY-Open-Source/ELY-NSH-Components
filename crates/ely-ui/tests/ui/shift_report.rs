//! 2225 ShiftReport: generated from compose; renders and answers its checks.

use ely_industry::{shift_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_report().shift("Shift B").date("Apr 4").figures(vec!["1,204".into(), "18".into(), "42 min".into()]).notes("Die 7 worn").on_handover(move |t: &String| said.set(format!("hand {t}").into())))))
}

#[test]
fn shift_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^42 min$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^42 min$/i", app.screen().texts());
    app.press("text:SIGN HANDOVER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hand Die 7 worn").unwrap(), "missing {}; on screen: {:?}", "text:said:hand Die 7 worn", app.screen().texts());
}
