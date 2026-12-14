//! 2575 MemoryEditor: generated from compose; renders and answers its checks.

use ely_nsh_ai::{MemoryEditorEvent, memory_editor};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ME_ADD".into(), "QV0S0".into()), ("ME_ASK".into(), "QV1S0".into()), ("ME_DONE".into(), "QV2S0".into()), ("ME_FORGET".into(), "QV3S0".into()), ("ME_HINT".into(), "QV4S0".into()), ("ME_NAME".into(), "QV5S0".into()), ("ME_NO".into(), "QV6S0".into()), ("ME_REMOVE".into(), "QV7S0 {tag}".into()), ("ME_SAVE".into(), "QV8S0".into()), ("ME_SCOPE".into(), "QV9S0".into()), ("ME_SCOPES".into(), "QV10S0 | QV10S1".into()), ("ME_TAGS".into(), "QV11S0".into()), ("ME_TAG_HINT".into(), "QV12S0".into()), ("ME_TEXT".into(), "QV13S0".into()), ("ME_TITLE".into(), "QV14S0".into()), ("ME_YES".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(memory_editor().title("Seats").text("Prefers aisle seats").on_save(move |e: &MemoryEditorEvent| { let MemoryEditorEvent::Save(t, _, s) = e else { return }; said.set(format!("save {t} {s}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(memory_editor().title("Seats").text("Prefers aisle seats").on_save(move |e: &MemoryEditorEvent| { let MemoryEditorEvent::Save(t, _, s) = e else { return }; said.set(format!("save {t} {s}").into()) }))))
}

#[test]
fn memory_editor_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
