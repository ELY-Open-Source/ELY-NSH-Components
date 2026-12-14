//! 1978 ChannelBanner: generated from compose; renders and answers its checks.

use ely_nsh_media::{channel_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_banner().name("Sky").on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn channel_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHORTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CB_LINE".into(), "QV0S0 {handle} {n}".into()), ("CB_MISSING".into(), "QV1S0".into()), ("CB_SUBSCRIBE".into(), "QV2S0".into()), ("CB_TABS".into(), "QV3S0".into()), ("CB_TAB_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_banner().name("Sky").on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_banner().name("Sky").on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn channel_banner_overrides_copy() {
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
