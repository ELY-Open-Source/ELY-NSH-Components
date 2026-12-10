//! 2284 WaterTreatment: generated from compose; renders and answers its checks.

use ely_industry::{water_treatment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_treatment().stage(2).readings(vec!["7.2".into(), "0.4 NTU".into(), "1.1 mg/L".into()]).ticks(vec!["06".into(), "07".into()]).turbidity(vec![0.5, 0.4]))))
}

#[test]
fn water_treatment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.4 NTU").unwrap(), "missing {}; on screen: {:?}", "text:0.4 NTU", app.screen().texts());
    assert!(app.screen().matches("text:CHLORINE").unwrap(), "missing {}; on screen: {:?}", "text:CHLORINE", app.screen().texts());
}
