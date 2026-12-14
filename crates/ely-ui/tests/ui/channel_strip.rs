//! 1293 ChannelStrip: generated from compose; renders and answers its checks.

use ely_nsh_audio::{channel_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_strip().name("Bass").level(-6.0).peak(-10.0).on_solo(move |v: &bool| said.set(format!("solo {v}").into())))))
}

#[test]
fn channel_strip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SOLO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:solo true").unwrap(), "missing {}; on screen: {:?}", "text:said:solo true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_GAIN".into(), "QV0S0".into()), ("CS_LEVEL".into(), "QV1S0".into()), ("CS_MUTE".into(), "QV2S0".into()), ("CS_PAN".into(), "QV3S0".into()), ("CS_PEAK".into(), "QV4S0".into()), ("CS_PEAK_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 {value}".into()), ("CS_SOLO".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_strip().name("Bass").level(-6.0).peak(-10.0).on_solo(move |v: &bool| said.set(format!("solo {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_strip().name("Bass").level(-6.0).peak(-10.0).on_solo(move |v: &bool| said.set(format!("solo {v}").into())))))
}

#[test]
fn channel_strip_overrides_copy() {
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
