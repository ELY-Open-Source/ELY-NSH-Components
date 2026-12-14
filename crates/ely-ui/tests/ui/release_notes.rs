//! 1176 ReleaseNotes: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{release_notes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(release_notes().versions(vec!["v2.0".into(), "v1.9".into()]).dates(vec!["1 Dec".into(), "1 Nov".into()]).notes(vec!["Dark mode".into()]).kinds(vec![0]).assets(vec!["ely.zip".into()]).on_download(move |i: &u32| said.set(format!("get {i}").into())))))
}

#[test]
fn release_notes_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ELY.ZIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:get 0").unwrap(), "missing {}; on screen: {:?}", "text:said:get 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RN_ASSETS".into(), "QV0S0".into()), ("RN_CHECKED".into(), "QV1S0 {item}".into()), ("RN_KINDS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("RN_LABEL".into(), "QV3S0".into()), ("RN_NO_ASSETS".into(), "QV4S0".into()), ("RN_TERMS".into(), "QV5S0 | QV5S1".into()), ("RN_VERSION".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(release_notes().versions(vec!["v2.0".into(), "v1.9".into()]).dates(vec!["1 Dec".into(), "1 Nov".into()]).notes(vec!["Dark mode".into()]).kinds(vec![0]).assets(vec!["ely.zip".into()]).on_download(move |i: &u32| said.set(format!("get {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(release_notes().versions(vec!["v2.0".into(), "v1.9".into()]).dates(vec!["1 Dec".into(), "1 Nov".into()]).notes(vec!["Dark mode".into()]).kinds(vec![0]).assets(vec!["ely.zip".into()]).on_download(move |i: &u32| said.set(format!("get {i}").into())))))
}

#[test]
fn release_notes_overrides_copy() {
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
