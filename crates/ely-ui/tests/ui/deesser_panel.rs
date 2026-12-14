//! 1355 DeesserPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{deesser_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(deesser_panel().spectrum(vec![0.2, 0.4, 0.8]).frequency(6500.0).amount(0.4).on_listen(move |v: &bool| said.set(format!("listen {v}").into())))))
}

#[test]
fn deesser_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LISTEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen true").unwrap(), "missing {}; on screen: {:?}", "text:said:listen true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DE_AMOUNT".into(), "QV0S0".into()), ("DE_BANDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("DE_FREQUENCY".into(), "QV2S0".into()), ("DE_HZ".into(), "QV3S0 {value}".into()), ("DE_LISTEN".into(), "QV4S0".into()), ("DE_MODES".into(), "QV5S0 | QV5S1".into()), ("DE_SPECTRUM".into(), "QV6S0".into()), ("DE_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 {freq} {db}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(deesser_panel().spectrum(vec![0.2, 0.4, 0.8]).frequency(6500.0).amount(0.4).on_listen(move |v: &bool| said.set(format!("listen {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(deesser_panel().spectrum(vec![0.2, 0.4, 0.8]).frequency(6500.0).amount(0.4).on_listen(move |v: &bool| said.set(format!("listen {v}").into())))))
}

#[test]
fn deesser_panel_overrides_copy() {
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
