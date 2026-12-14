//! 1992 AutoplayToggle: generated from compose; renders and answers its checks.

use ely_nsh_media::{autoplay_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(autoplay_toggle().autoplay(true).title("Gulls").seconds(5).on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn autoplay_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CANCEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AP_ANNOUNCE".into(), "QV0S0 {label}".into()), ("AP_CANCEL".into(), "QV1S0".into()), ("AP_HINT".into(), "QV2S0".into()), ("AP_IN".into(), "QV3S0 {n}".into()), ("AP_LABEL".into(), "QV4S0".into()), ("AP_OFF".into(), "QV5S0".into()), ("AP_ON".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(autoplay_toggle().autoplay(true).title("Gulls").seconds(5).on_cancel(move || said.set("cancel".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(autoplay_toggle().autoplay(true).title("Gulls").seconds(5).on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn autoplay_toggle_overrides_copy() {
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
