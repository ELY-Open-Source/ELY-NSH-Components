//! 2321 IrradianceChart: generated from compose; renders and answers its checks.

use ely_energy::{irradiance_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(irradiance_chart().now(860.0).hours(vec!["10".into(), "11".into()]).global(vec![610.0, 720.0]).plane(vec![780.0, 860.0]))))
}

#[test]
fn irradiance_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/860/").unwrap(), "missing {}; on screen: {:?}", "text:/860/", app.screen().texts());
}
