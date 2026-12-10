//! 2221 MeterReading: generated from compose; renders and answers its checks.

use ely_industry::{meter_reading};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(meter_reading().tag("FQ-12").previous(1840.5).unit("m³").on_save(move |v: &f64| said.set(format!("save {v}").into())))))
}

#[test]
fn meter_reading_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/1840\\.5/").unwrap(), "missing {}; on screen: {:?}", "label:/1840\\.5/", app.screen().texts());
    app.press("text:SAVE READING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1840.5").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1840.5", app.screen().texts());
}
