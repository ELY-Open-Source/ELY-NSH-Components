//! 1492 MultistreamTargets: generated from compose; renders and answers its checks.

use ely_nsh_video::{MultistreamTargetsEvent, multistream_targets};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multistream_targets().targets(vec!["Twitch".into(), "YouTube".into()]).on(vec![0]).states(vec![0, 3]).on_toggle(move |e: &MultistreamTargetsEvent| if let MultistreamTargetsEvent::Toggle(i, v) = e { said.set(format!("toggle {i} {v}").into()) }))))
}

#[test]
fn multistream_targets_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/YouTube/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:toggle 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:toggle 1 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MT_ADD".into(), "QV0S0".into()), ("MT_OFF".into(), "QV1S0".into()), ("MT_ON".into(), "QV2S0".into()), ("MT_STATES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multistream_targets().targets(vec!["Twitch".into(), "YouTube".into()]).on(vec![0]).states(vec![0, 3]).on_toggle(move |e: &MultistreamTargetsEvent| if let MultistreamTargetsEvent::Toggle(i, v) = e { said.set(format!("toggle {i} {v}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multistream_targets().targets(vec!["Twitch".into(), "YouTube".into()]).on(vec![0]).states(vec![0, 3]).on_toggle(move |e: &MultistreamTargetsEvent| if let MultistreamTargetsEvent::Toggle(i, v) = e { said.set(format!("toggle {i} {v}").into()) }))))
}

#[test]
fn multistream_targets_overrides_copy() {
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
