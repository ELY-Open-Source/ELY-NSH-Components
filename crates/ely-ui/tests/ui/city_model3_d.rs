//! 2447 CityModel3D: generated from compose; renders and answers its checks.

use ely_nsh_gov::{city_model3_d};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(city_model3_d().layers(vec!["Buildings".into(), "Roads".into()]).heading(90.0).on_layers(move |v: &Vec<String>| said.set(format!("layers {}", v.len()).into())))))
}

#[test]
fn city_model3_d_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Camera heading").unwrap(), "missing {}; on screen: {:?}", "label:Camera heading", app.screen().texts());
    app.press("text:/^Roads$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:layers 1").unwrap(), "missing {}; on screen: {:?}", "text:said:layers 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("C3_HEADING".into(), "QV0S0".into()), ("C3_LAYERS".into(), "QV1S0".into()), ("C3_NO_RENDER".into(), "QV2S0".into()), ("C3_RENDER".into(), "QV3S0".into()), ("C3_VIEW".into(), "QV4S0".into()), ("C3_VIEWS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(city_model3_d().layers(vec!["Buildings".into(), "Roads".into()]).heading(90.0).on_layers(move |v: &Vec<String>| said.set(format!("layers {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(city_model3_d().layers(vec!["Buildings".into(), "Roads".into()]).heading(90.0).on_layers(move |v: &Vec<String>| said.set(format!("layers {}", v.len()).into())))))
}

#[test]
fn city_model3_d_overrides_copy() {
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
