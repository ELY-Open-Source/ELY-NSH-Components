//! 2535 ModelSwitcher: generated from compose; renders and answers its checks.

use ely_nsh_ai::{model_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_switcher().models(vec!["Atlas".into(), "Atlas Mini".into()]).contexts(vec!["200K".into(), "64K".into()]).speeds(vec!["Fast".into(), "Fastest".into()]).prices(vec!["$3".into(), "$0.4".into()]).value(1))))
}

#[test]
fn model_switcher_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:64K").unwrap(), "missing {}; on screen: {:?}", "text:64K", app.screen().texts());
    assert!(app.screen().matches("text:/Atlas Mini/i").unwrap(), "missing {}; on screen: {:?}", "text:/Atlas Mini/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MS_CHECKED".into(), "QV0S0 {item}".into()), ("MS_LABEL".into(), "QV1S0".into()), ("MS_SPECS".into(), "QV2S0".into()), ("MS_TERMS".into(), "QV3S0 | QV3S1 | QV3S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_switcher().models(vec!["Atlas".into(), "Atlas Mini".into()]).contexts(vec!["200K".into(), "64K".into()]).speeds(vec!["Fast".into(), "Fastest".into()]).prices(vec!["$3".into(), "$0.4".into()]).value(1))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_switcher().models(vec!["Atlas".into(), "Atlas Mini".into()]).contexts(vec!["200K".into(), "64K".into()]).speeds(vec!["Fast".into(), "Fastest".into()]).prices(vec!["$3".into(), "$0.4".into()]).value(1))))
}

#[test]
fn model_switcher_overrides_copy() {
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
