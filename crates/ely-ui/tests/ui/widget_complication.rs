//! 1535 WidgetComplication: generated from compose; renders and answers its checks.

use ely_home::{widget_complication};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(widget_complication().title("Indoor").value("21.5").unit("°C"))))
}

#[test]
fn widget_complication_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/21.5/").unwrap(), "missing {}; on screen: {:?}", "label:/21.5/", app.screen().texts());
}
