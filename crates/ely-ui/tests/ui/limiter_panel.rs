//! 1353 LimiterPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{limiter_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(limiter_panel().ceiling(-1.0).levels(vec![-3.0, -1.0]).on_true_peak(move |v: &bool| said.set(format!("tp {v}").into())))))
}

#[test]
fn limiter_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/-1.0/").unwrap(), "missing {}; on screen: {:?}", "label:/-1.0/", app.screen().texts());
    app.press("label:True peak limiting").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tp true").unwrap(), "missing {}; on screen: {:?}", "text:said:tp true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LI_CEILING".into(), "QV0S0".into()), ("LI_FIGURE".into(), "QV1S0".into()), ("LI_OFF".into(), "QV2S0".into()), ("LI_ON".into(), "QV3S0".into()), ("LI_PEAKS".into(), "QV4S0".into()), ("LI_PEAK_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 {value}".into()), ("LI_SIDES".into(), "QV6S0 | QV6S1".into()), ("LI_TRUE_PEAK".into(), "QV7S0".into()), ("LI_TRUE_PEAK_HINT".into(), "QV8S0".into()), ("LI_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(limiter_panel().ceiling(-1.0).levels(vec![-3.0, -1.0]).on_true_peak(move |v: &bool| said.set(format!("tp {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(limiter_panel().ceiling(-1.0).levels(vec![-3.0, -1.0]).on_true_peak(move |v: &bool| said.set(format!("tp {v}").into())))))
}

#[test]
fn limiter_panel_overrides_copy() {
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
