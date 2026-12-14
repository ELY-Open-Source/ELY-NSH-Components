//! 1669 AmbientLighting: generated from compose; renders and answers its checks.

use ely_nsh_car::{ambient_lighting};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ambient_lighting().level(60.0).on_music(move |v: &bool| said.set(format!("music {v}").into())))))
}

#[test]
fn ambient_lighting_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Sync to music/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:music true").unwrap(), "missing {}; on screen: {:?}", "text:said:music true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AL_COLOR".into(), "QV0S0".into()), ("AL_LEVEL".into(), "QV1S0".into()), ("AL_MUSIC".into(), "QV2S0".into()), ("AL_OFF".into(), "QV3S0".into()), ("AL_ON".into(), "QV4S0".into()), ("AL_PERCENT".into(), "QV5S0 {value}".into()), ("AL_SWATCHES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ambient_lighting().level(60.0).on_music(move |v: &bool| said.set(format!("music {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ambient_lighting().level(60.0).on_music(move |v: &bool| said.set(format!("music {v}").into())))))
}

#[test]
fn ambient_lighting_overrides_copy() {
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
