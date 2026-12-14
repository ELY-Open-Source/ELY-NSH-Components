//! 1503 ColorTempSlider: generated from compose; renders and answers its checks.

use ely_nsh_home::{color_temp_slider};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_temp_slider().kelvin(3000.0).on_change(move |k: &f64| said.set(format!("kelvin {k}").into())))))
}

#[test]
fn color_temp_slider_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DAYLIGHT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kelvin 6500").unwrap(), "missing {}; on screen: {:?}", "text:said:kelvin 6500", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_KELVIN".into(), "QV0S0 {value}".into()), ("CT_LABEL".into(), "QV1S0".into()), ("CT_PRESET".into(), "QV2S0".into()), ("CT_PRESETS".into(), "QV3S0 | QV3S1 | QV3S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_temp_slider().kelvin(3000.0).on_change(move |k: &f64| said.set(format!("kelvin {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(color_temp_slider().kelvin(3000.0).on_change(move |k: &f64| said.set(format!("kelvin {k}").into())))))
}

#[test]
fn color_temp_slider_overrides_copy() {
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
