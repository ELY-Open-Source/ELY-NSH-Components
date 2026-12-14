//! 2221 MeterReading: generated from compose; renders and answers its checks.

use ely_nsh_industry::{meter_reading};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(meter_reading().tag("FQ-12").previous(1840.5).unit("m³").on_save(move |v: &f64| said.set(format!("save {v}").into())))))
}

#[test]
fn meter_reading_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/1840\\.5/").unwrap(), "missing {}; on screen: {:?}", "label:/1840\\.5/", app.screen().texts());
    app.press("text:SAVE READING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1840.5").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1840.5", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MR_LAST".into(), "QV0S0".into()), ("MR_MOVED".into(), "QV1S0 {n} {unit}".into()), ("MR_NEW".into(), "QV2S0".into()), ("MR_SAVE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(meter_reading().tag("FQ-12").previous(1840.5).unit("m³").on_save(move |v: &f64| said.set(format!("save {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(meter_reading().tag("FQ-12").previous(1840.5).unit("m³").on_save(move |v: &f64| said.set(format!("save {v}").into())))))
}

#[test]
fn meter_reading_overrides_copy() {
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
