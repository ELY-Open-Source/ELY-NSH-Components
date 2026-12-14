//! 1031 BadgeShelf: generated from compose; renders and answers its checks.

use ely_nsh_education::{badge_shelf};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(badge_shelf().badges(vec!["First quiz".into(), "Night owl".into()]).earned(vec![0]).rules(vec!["Finish a quiz.".into(), "Study after 22:00.".into()]).on_select(move |i: &u32| said.set(format!("badge {i}").into()))))
}

#[test]
fn badge_shelf_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Night owl").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:badge 1").unwrap(), "missing {}; on screen: {:?}", "text:said:badge 1", app.screen().texts());
    assert!(app.screen().matches("text:Study after 22:00.").unwrap(), "missing {}; on screen: {:?}", "text:Study after 22:00.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BS_EARNED".into(), "QV0S0 {n} {total}".into()), ("BS_FORMAT".into(), "QV1S0 {value}".into()), ("BS_PROGRESS".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(badge_shelf().badges(vec!["First quiz".into(), "Night owl".into()]).earned(vec![0]).rules(vec!["Finish a quiz.".into(), "Study after 22:00.".into()]).on_select(move |i: &u32| said.set(format!("badge {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(badge_shelf().badges(vec!["First quiz".into(), "Night owl".into()]).earned(vec![0]).rules(vec!["Finish a quiz.".into(), "Study after 22:00.".into()]).on_select(move |i: &u32| said.set(format!("badge {i}").into()))))
}

#[test]
fn badge_shelf_overrides_copy() {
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
