//! 2235 LabelPrinting: generated from compose; renders and answers its checks.

use ely_nsh_industry::{label_printing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(label_printing().product("Bracket B-12").lot("L-0420").code("0420123456789").on_print(move |v: &f64| said.set(format!("print {v}").into())))))
}

#[test]
fn label_printing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PRINT LABEL >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:PRINT LABEL >> nth=0", app.screen().texts());
    app.press("text:PRINT LABEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print 1").unwrap(), "missing {}; on screen: {:?}", "text:said:print 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LP_CODE".into(), "QV0S0 {code}".into()), ("LP_COPIES".into(), "QV1S0".into()), ("LP_PRINT".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(label_printing().product("Bracket B-12").lot("L-0420").code("0420123456789").on_print(move |v: &f64| said.set(format!("print {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(label_printing().product("Bracket B-12").lot("L-0420").code("0420123456789").on_print(move |v: &f64| said.set(format!("print {v}").into())))))
}

#[test]
fn label_printing_overrides_copy() {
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
