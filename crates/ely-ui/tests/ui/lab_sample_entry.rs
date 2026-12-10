//! 2296 LabSampleEntry: generated from compose; renders and answers its checks.

use ely_industry::{LabSampleEntryEvent, lab_sample_entry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lab_sample_entry().point("Reactor R-2 outlet").on_save(move |e: &LabSampleEntryEvent| { let LabSampleEntryEvent::Save(_, p, _) = e; said.set(format!("save {p}").into()) }))))
}

#[test]
fn lab_sample_entry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Reactor R-2 outlet/i").unwrap(), "missing {}; on screen: {:?}", "text:/Reactor R-2 outlet/i", app.screen().texts());
    app.press("text:RECORD SAMPLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 7").unwrap(), "missing {}; on screen: {:?}", "text:said:save 7", app.screen().texts());
}
