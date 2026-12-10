//! 0371 SectorHeatmap: generated from compose; renders and answers its checks.

use ely_finance::{sector_heatmap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sector_heatmap().sectors(vec!["TECH".into(), "ENERGY".into()]).weights(vec![30.0, 5.0]).moves(vec!["+1.2%".into(), "-0.8%".into()])))
}

#[test]
fn sector_heatmap_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Performance scale").unwrap(), "missing {}; on screen: {:?}", "label:Performance scale", app.screen().texts());
}
