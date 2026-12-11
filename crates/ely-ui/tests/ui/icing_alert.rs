//! 2332 IcingAlert: generated from compose; renders and answers its checks.

use ely_energy::{icing_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(icing_alert().turbines(vec!["WTG-09".into()]).temperatures(vec!["-6.2 °C".into()]).on_de_ice(move || said.set("deice".into())))))
}

#[test]
fn icing_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WTG-09").unwrap(), "missing {}; on screen: {:?}", "text:WTG-09", app.screen().texts());
    app.press("text:START DE-ICING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deice").unwrap(), "missing {}; on screen: {:?}", "text:said:deice", app.screen().texts());
}
