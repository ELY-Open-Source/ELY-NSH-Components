//! 0938 ReadingView: generated from compose; renders and answers its checks.

use ely_nsh_education::{reading_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reading_view().title("Why charts").headings(vec!["Start".into(), "Scale".into()]).bodies(vec!["Charts show shape.".into(), "Axes set scale.".into()]).on_page(move |i: &u32| said.set(format!("page {i}").into()))))
}

#[test]
fn reading_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Charts show shape.").unwrap(), "missing {}; on screen: {:?}", "text:Charts show shape.", app.screen().texts());
    app.press("label:Next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Axes set scale.").unwrap(), "missing {}; on screen: {:?}", "text:Axes set scale.", app.screen().texts());
    assert!(app.screen().matches("text:said:page 1").unwrap(), "missing {}; on screen: {:?}", "text:said:page 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RV_CONTENTS".into(), "QV0S0 {heading}".into()), ("RV_ELLIPSIS".into(), "QV1S0".into()), ("RV_LOOK".into(), "QV2S0".into()), ("RV_LOOKS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("RV_NEXT".into(), "QV4S0".into()), ("RV_PAGE".into(), "QV5S0 {n}".into()), ("RV_PAGES".into(), "QV6S0".into()), ("RV_PREVIOUS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reading_view().title("Why charts").headings(vec!["Start".into(), "Scale".into()]).bodies(vec!["Charts show shape.".into(), "Axes set scale.".into()]).on_page(move |i: &u32| said.set(format!("page {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reading_view().title("Why charts").headings(vec!["Start".into(), "Scale".into()]).bodies(vec!["Charts show shape.".into(), "Axes set scale.".into()]).on_page(move |i: &u32| said.set(format!("page {i}").into()))))
}

#[test]
fn reading_view_overrides_copy() {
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
