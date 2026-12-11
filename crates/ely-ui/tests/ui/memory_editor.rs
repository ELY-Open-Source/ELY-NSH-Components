//! 2575 MemoryEditor: generated from compose; renders and answers its checks.

use ely_ai::{MemoryEditorEvent, memory_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(memory_editor().title("Seats").text("Prefers aisle seats").on_save(move |e: &MemoryEditorEvent| { let MemoryEditorEvent::Save(t, _, s) = e else { return }; said.set(format!("save {t} {s}").into()) }))))
}

#[test]
fn memory_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PROJECT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE MEMORY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Seats 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save Seats 1", app.screen().texts());
}
