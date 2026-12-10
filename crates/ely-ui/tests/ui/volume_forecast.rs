//! 0811 VolumeForecast: generated from compose; renders and answers its checks.

use ely_logistics::{volume_forecast};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(volume_forecast().days(vec!["MON".into(), "TUE".into()]).base(vec![1000.0, 1400.0])))
}

#[test]
fn volume_forecast_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2400").unwrap(), "missing {}; on screen: {:?}", "text:2400", app.screen().texts());
    assert!(app.screen().matches("text:TUE").unwrap(), "missing {}; on screen: {:?}", "text:TUE", app.screen().texts());
}
