//! 1285 TransportBar: generated from compose; renders and answers its checks.

use ely_nsh_audio::{transport_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(transport_bar().position(128).tempo(120.0).on_click(move |v: &bool| said.set(format!("click {v}").into())))))
}

#[test]
fn transport_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLICK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:click true").unwrap(), "missing {}; on screen: {:?}", "text:said:click true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TB_CLICK".into(), "QV0S0".into()), ("TB_COUNTER".into(), "QV1S0".into()), ("TB_COUNTER_WORDS".into(), "QV2S0 | QV2S1 {value}".into()), ("TB_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7".into()), ("TB_TEMPO".into(), "QV4S0".into()), ("TB_TEMPO_WORDS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(transport_bar().position(128).tempo(120.0).on_click(move |v: &bool| said.set(format!("click {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(transport_bar().position(128).tempo(120.0).on_click(move |v: &bool| said.set(format!("click {v}").into())))))
}

#[test]
fn transport_bar_overrides_copy() {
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
