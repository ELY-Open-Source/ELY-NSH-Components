//! 0745 ExpiryTracker: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{expiry_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(expiry_tracker().weeks(vec!["W1".into()]).units(vec![12.0]).lots(vec!["LOT 2611".into(), "LOT 2702".into()]).dates(vec!["DEC 14".into(), "MAR 3".into()]).within(vec![1, 10])))
}

#[test]
fn expiry_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LOT 2611").unwrap(), "missing {}; on screen: {:?}", "text:LOT 2611", app.screen().texts());
    assert!(!app.screen().matches("text:LOT 2702").unwrap(), "still shows {}; on screen: {:?}", "text:LOT 2702", app.screen().texts());
    app.press("text:12 WEEKS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:LOT 2702").unwrap(), "missing {}; on screen: {:?}", "text:LOT 2702", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EX_CHART".into(), "QV0S0".into()), ("EX_LOTS".into(), "QV1S0".into()), ("EX_NONE".into(), "QV2S0".into()), ("EX_SERIES".into(), "QV3S0".into()), ("EX_UNIT".into(), "QV4S0".into()), ("EX_WINDOW".into(), "QV5S0".into()), ("EX_WINDOWS".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(expiry_tracker().weeks(vec!["W1".into()]).units(vec![12.0]).lots(vec!["LOT 2611".into(), "LOT 2702".into()]).dates(vec!["DEC 14".into(), "MAR 3".into()]).within(vec![1, 10])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(expiry_tracker().weeks(vec!["W1".into()]).units(vec![12.0]).lots(vec!["LOT 2611".into(), "LOT 2702".into()]).dates(vec!["DEC 14".into(), "MAR 3".into()]).within(vec![1, 10])))
}

#[test]
fn expiry_tracker_overrides_copy() {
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
