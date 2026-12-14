//! 2214 TechnicianDispatch: generated from compose; renders and answers its checks.

use ely_nsh_industry::{TechnicianDispatchEvent, technician_dispatch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(technician_dispatch().technicians(vec!["Ana Ruiz".into(), "Ben Ito".into()]).statuses(vec![0, 2]).jobs(vec!["WO-5521".into()]).places(vec!["Area 2".into()]).on_assign(move |e: &TechnicianDispatchEvent| { let TechnicianDispatchEvent::Assign(t, j) = e; said.set(format!("assign {t} {j}").into()) }))))
}

#[test]
fn technician_dispatch_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Ana Ruiz/").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DISPATCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:assign 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:assign 0 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TD_ASSIGN".into(), "QV0S0".into()), ("TD_CREW".into(), "QV1S0".into()), ("TD_JOBS".into(), "QV2S0".into()), ("TD_PRESENCE".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 {n} | QV3S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(technician_dispatch().technicians(vec!["Ana Ruiz".into(), "Ben Ito".into()]).statuses(vec![0, 2]).jobs(vec!["WO-5521".into()]).places(vec!["Area 2".into()]).on_assign(move |e: &TechnicianDispatchEvent| { let TechnicianDispatchEvent::Assign(t, j) = e; said.set(format!("assign {t} {j}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(technician_dispatch().technicians(vec!["Ana Ruiz".into(), "Ben Ito".into()]).statuses(vec![0, 2]).jobs(vec!["WO-5521".into()]).places(vec!["Area 2".into()]).on_assign(move |e: &TechnicianDispatchEvent| { let TechnicianDispatchEvent::Assign(t, j) = e; said.set(format!("assign {t} {j}").into()) }))))
}

#[test]
fn technician_dispatch_overrides_copy() {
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
