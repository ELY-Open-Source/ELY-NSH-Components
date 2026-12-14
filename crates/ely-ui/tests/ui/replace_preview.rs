//! 1260 ReplacePreview: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{replace_preview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(replace_preview().lines(vec!["let colour = 1;".into(), "x".into()]).find("colour").replace("color").on_apply(move |e: &ely_nsh_devtools::ReplacePreviewEvent| { let ely_nsh_devtools::ReplacePreviewEvent::Apply(f, r) = e; said.set(format!("apply {f} {r}").into()) }))))
}

#[test]
fn replace_preview_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/let color = 1;/").unwrap(), "missing {}; on screen: {:?}", "text:/let color = 1;/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RP_ALL".into(), "QV0S0 {n}".into()), ("RP_COUNTS".into(), "QV1S0 {n} | QV1S1 {n}".into()), ("RP_FIND".into(), "QV2S0".into()), ("RP_FIND_HINT".into(), "QV3S0".into()), ("RP_LABEL".into(), "QV4S0".into()), ("RP_MODES".into(), "QV5S0 | QV5S1".into()), ("RP_REPLACE".into(), "QV6S0".into()), ("RP_REPLACE_HINT".into(), "QV7S0".into()), ("RP_SIDES".into(), "QV8S0 | QV8S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(replace_preview().lines(vec!["let colour = 1;".into(), "x".into()]).find("colour").replace("color").on_apply(move |e: &ely_nsh_devtools::ReplacePreviewEvent| { let ely_nsh_devtools::ReplacePreviewEvent::Apply(f, r) = e; said.set(format!("apply {f} {r}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(replace_preview().lines(vec!["let colour = 1;".into(), "x".into()]).find("colour").replace("color").on_apply(move |e: &ely_nsh_devtools::ReplacePreviewEvent| { let ely_nsh_devtools::ReplacePreviewEvent::Apply(f, r) = e; said.set(format!("apply {f} {r}").into()) }))))
}

#[test]
fn replace_preview_overrides_copy() {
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
