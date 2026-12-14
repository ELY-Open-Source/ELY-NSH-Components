//! 2242 SpcChart: generated from compose; renders and answers its checks.

use ely_nsh_industry::{spc_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spc_chart().means(vec![10.0, 10.2, 11.4]).ticks(vec!["1".into(), "2".into(), "3".into()]).limits(vec![11.0, 10.0, 9.0]).unit("mm"))))
}

#[test]
fn spc_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/SPC status Out of control/").unwrap(), "missing {}; on screen: {:?}", "label:/SPC status Out of control/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SX_CONTROL".into(), "QV0S0".into()), ("SX_IN".into(), "QV1S0".into()), ("SX_OUT".into(), "QV2S0".into()), ("SX_POINTS".into(), "QV3S0 {n}".into()), ("SX_SERIES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("SX_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spc_chart().means(vec![10.0, 10.2, 11.4]).ticks(vec!["1".into(), "2".into(), "3".into()]).limits(vec![11.0, 10.0, 9.0]).unit("mm"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(spc_chart().means(vec![10.0, 10.2, 11.4]).ticks(vec!["1".into(), "2".into(), "3".into()]).limits(vec![11.0, 10.0, 9.0]).unit("mm"))))
}

#[test]
fn spc_chart_overrides_copy() {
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
