//! 1327 ScaleSelector: generated from compose; renders and answers its checks.

use ely_nsh_audio::{scale_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scale_selector().roots(vec!["C".into(), "D".into()]).scales(vec!["Major".into(), "Minor".into()]).steps(vec!["0 2 4 5 7 9 11".into(), "0 2 3 5 7 8 10".into()]))))
}

#[test]
fn scale_selector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:C D E F G A B").unwrap(), "missing {}; on screen: {:?}", "text:C D E F G A B", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_CHECKED".into(), "QV0S0 {item}".into()), ("SE_NOTES".into(), "QV1S0".into()), ("SE_PICK".into(), "QV2S0".into()), ("SE_ROOT".into(), "QV3S0".into()), ("SE_SCALES".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scale_selector().roots(vec!["C".into(), "D".into()]).scales(vec!["Major".into(), "Minor".into()]).steps(vec!["0 2 4 5 7 9 11".into(), "0 2 3 5 7 8 10".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scale_selector().roots(vec!["C".into(), "D".into()]).scales(vec!["Major".into(), "Minor".into()]).steps(vec!["0 2 4 5 7 9 11".into(), "0 2 3 5 7 8 10".into()]))))
}

#[test]
fn scale_selector_overrides_copy() {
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
