import json
import unittest
from pathlib import Path

import ci
import perf
import source

BUTTON = Path("crates/ely-base/src/styled/button.rs")
BAR = Path("crates/ely-finance/src/bar.rs")

BASE = '''//! 0001 Button: a press target.
pub enum ButtonVariant {
    /// Outline.
    #[default]
    Outline,
    Primary,
}
pub struct ButtonProps {
    pub label: Prop<SharedString>,
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    #[prop(default)]
    pub size: Prop<Size>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    nsh_base::button().hit_slop(move || touch_slop(size)).child(text(props.label))
}
'''

DOMAIN = '''//! 0395 Bar: buttons in a row.
use ely_nsh_base::{button, h_stack};
pub struct BarProps {
    pub size: Prop<Size>,
}
#[component]
pub fn Bar(props: BarProps, cx: Scope<BarEvent>) -> impl IntoElement {
    h_stack().child(button().label("a"))
}
'''

ROOT = source.CRATES.parent
SAMPLE = Path(__file__).with_name("ci_sample")


def component(path, text):
    return source.parse(ROOT / path, text)


def scan(check, lines, suffix):
    """Line numbers `check` flags in a sample file of `lines`."""
    path = SAMPLE.with_suffix(suffix)
    path.write_text("\n".join(lines), encoding="utf-8")
    try:
        return [f.split(":")[1] for f in check([path])]
    finally:
        path.unlink()


class CiTest(unittest.TestCase):
    def found(self, base=BASE, domain=DOMAIN):
        return [component(BUTTON, base), component(BAR, domain)]

    def test_repository_passes_its_implemented_checks(self):
        results, lints = ci.run()
        self.assertEqual(lints, [])
        for r in results:
            if r.number not in (4, 6, 8, 10):
                self.assertEqual(r.failures, [], r.number)

    def test_exit_code_splits_device_items(self):
        device = [ci.Result(8, ["slow"]), ci.Result(1, [])]
        other = [ci.Result(8, []), ci.Result(1, ["missing"])]
        self.assertEqual(ci.exit_code(device, [], False), 0)
        self.assertEqual(ci.exit_code(device, [], True), 1)
        self.assertEqual(ci.exit_code(other, [], False), 1)
        self.assertEqual(ci.exit_code(other, [], True), 0)
        self.assertEqual(ci.exit_code(other[:1], ["lint"], False), 1)
        self.assertEqual(ci.exit_code(other[:1], ["lint"], True), 0)

    def test_coverage(self):
        records = [{"number": "0001", "name": "Button", "demo": "d", "test": "t"},
                   {"number": "0002", "name": "IconButton", "demo": None, "test": "t"}]
        index = {"0001": {t: {"orthographic-light": "x"} for t in ("ios", "android", "macos", "windows", "linux")}}
        failures = ci.check_coverage(records, index)
        self.assertEqual(failures, ["1 个组件缺 demo 或单测", "0002 IconButton 缺 demo", "0001 Button 缺 web 快照"])

    def test_themes_need_every_web_theme(self):
        records = [{"number": "0001", "name": "Button", "demo": "d", "test": "t"}]
        folders = ci.snapshots.theme_folders()
        index = {"0001": {"web": {f: "x" for f in folders[1:]}}}
        self.assertEqual(ci.check_themes(records, index), [f"0001 Button 缺 1 个主题快照，首个 {folders[0]}"])

    def test_perf_needs_every_declared_scenario_on_every_device(self):
        records = [{"number": "0001", "name": "Button", "aliasOf": None},
                   {"number": "0002", "name": "IconButton", "aliasOf": None},
                   {"number": "0003", "name": "Pill", "aliasOf": {"number": "0001"}},
                   {"number": "0141", "name": "DataTable", "aliasOf": None},
                   {"number": "0146", "name": "List", "aliasOf": None}]
        ok = {"name": "0001 Button press", "frames": 300, "windows": 4, "exact": False, "over_p95": 0, "over_p99": 0,
              "dropped": 0.0, "max": 6.0}
        slow = {**ok, "name": "0002 IconButton press", "over_p99": 6, "max": 20.0}
        short = {"name": "0002 IconButton press", "exact": False, "error": "no frames in its 5 lines"}
        stray = {**ok, "name": "0002 Button press"}
        old = {**ok, "name": "0001 Button mount and theme", "max": 30.0, "over_p99": 6}
        table, scroll, theme = ({**ok, "name": n} for n in (*ci.REQUIRED, "0146 List theme"))
        declared = ["0001 Button press", "0002 IconButton press", *ci.REQUIRED, "0146 List theme"]
        results = source.ROOT / ".nsh" / "test-perf"
        results.mkdir(parents=True, exist_ok=True)
        rest = [table, scroll, theme]
        try:
            (results / "windows.json").write_text(json.dumps({"device": "windows", "scenarios": [ok, slow, *rest]}))
            (results / "ios.json").write_text(json.dumps({"device": "ios", "scenarios": [ok, stray, *rest]}))
            (results / "macos.json").write_text(json.dumps({"device": "macos", "scenarios": [ok, short, *rest]}))
            (results / "omarchy.json").write_text(json.dumps({"device": "omarchy", "scenarios": [ok, old, slow, table, theme]}))
            failures = ci.check_perf(records, results, declared)
        finally:
            for path in results.iterdir():
                path.unlink()
            results.rmdir()
        self.assertEqual(failures, ["ios 0002 Button press: 编号与名称不对应主组件", "ios 1 个结果不对应现有场景，首个 0002 Button press",
                                    "ios 缺 1 个场景的帧测，首个 0002 IconButton press",
                                    "android 无帧测报告", "macos 0002 IconButton press: no frames in its 5 lines",
                                    "windows 0002 IconButton press: 约 300 帧 4 个 120 帧窗口（上界） 超 8.33ms ≤0 帧（容许 15）"
                                    " 超 11ms ≤6 帧（容许 3） 掉帧 ≤0.00% max ≤20.00ms",
                                    "omarchy 1 个结果不对应现有场景，首个 0001 Button mount and theme",
                                    "omarchy 缺必测场景 0146 List index scroll 100k",
                                    "omarchy 缺 1 个场景的帧测，首个 0146 List index scroll 100k",
                                    "omarchy 0002 IconButton press: 约 300 帧 4 个 120 帧窗口（上界） 超 8.33ms ≤0 帧（容许 15）"
                                    " 超 11ms ≤6 帧（容许 3） 掉帧 ≤0.00% max ≤20.00ms"])

    def test_perf_needs_a_scenario_for_every_main_component(self):
        records = [{"number": "0001", "name": "Button", "aliasOf": None}, {"number": "0002", "name": "IconButton", "aliasOf": None}]
        failures = ci.check_perf(records, source.ROOT / ".nsh" / "no-perf", ["0001 Button press"])
        self.assertEqual(failures[0], "0002 IconButton 无帧测场景")

    def test_required_scrolls_are_declared(self):
        self.assertLessEqual(set(ci.REQUIRED), set(perf.scenarios("perf")))

    def test_omarchy_needs_its_run_record(self):
        path = source.ROOT / ".nsh" / "test-omarchy.json"
        self.assertEqual(ci.check_omarchy(path), ["无 Omarchy 主题切换记录 test-omarchy.json"])
        frames = {"name": "omarchy switch 1", "exact": True, "frames": 30, "p95": 2.0, "p99": 3.0, "dropped": 0.0,
                  "pass": True}
        modes = ["dark", "light", "dark", "light", "dark"]
        switches = [{"theme": t, "mode": m, "before": b, "shown": m, "contrast": 12.0, "title_ms": 100, "scheme_ms": 120,
                     "ms": 120, "frames": frames} for t, m, b in zip("abcde", modes, ["light"] + modes)]
        path.parent.mkdir(exist_ok=True)
        try:
            path.write_text(json.dumps({"switches": switches, "state_kept": True, "theme_errors": []}))
            self.assertEqual(ci.check_omarchy(path), [])
        finally:
            path.unlink()

    def test_similar_components_fail(self):
        twin = BASE.replace("0001 Button", "0002 Twin").replace("fn Button(", "fn Twin(")
        failures = ci.check_similar([component(BUTTON, BASE), component(Path("crates/ely-base/src/styled/twin.rs"), twin)])
        self.assertEqual(failures, ["0001 Button ~ 0002 Twin: 1.00"])

    def test_samples_pass(self):
        found = self.found()
        self.assertEqual(ci.check_composition(found), [])
        self.assertEqual(ci.check_access(found), [])
        self.assertEqual(ci.check_props(found), [])

    def test_manifest_difference(self):
        catalog = [{"number": "0001", "name": "Button"}, {"number": "0002", "name": "IconButton"}]
        manifest = [{"number": "0001", "name": "Button"}, {"number": "0002", "name": "IconBtn"}]
        failures = ci.check_manifest(catalog, manifest)
        self.assertIn("缺 0002 IconButton", failures)
        self.assertIn("多 0002 IconBtn", failures)
        self.assertEqual(ci.check_manifest(catalog, catalog), [])
        self.assertEqual(ci.check_manifest(catalog, None), ["manifest.json 不存在"])

    def test_domain_primitive_and_nsh_base(self):
        domain = DOMAIN.replace('h_stack().child(button().label("a"))', 'view().child(nsh_base::button())')
        failures = ci.check_composition(self.found(domain=domain))
        self.assertTrue(any("底层控件 view()" in f for f in failures), failures)
        self.assertTrue(any("nsh_base" in f for f in failures), failures)

    def test_domain_may_call_base_text(self):
        domain = DOMAIN.replace("use ely_nsh_base::{button, h_stack};", "use ely_nsh_base::{button, h_stack, text};")
        domain = domain.replace('button().label("a")', 'text("a")')
        self.assertEqual(ci.check_composition(self.found(domain=domain)), [])

    def test_half_a_component_header_fails(self):
        self.assertRaisesRegex(ValueError, "needs both", source.parse, ROOT / BAR, DOMAIN.replace("//! 0395 Bar:", "//! Bar:"))
        self.assertRaisesRegex(ValueError, "needs both", source.parse, ROOT / BAR, DOMAIN.replace("#[component]\n", ""))
        self.assertIsNone(source.parse(ROOT / BAR, "//! Helpers.\npub fn helper() {}\n"))

    def test_domain_qualified_primitive(self):
        domain = DOMAIN.replace('h_stack().child(button().label("a"))', 'nsh_core::prelude::view()')
        failures = ci.check_composition(self.found(domain=domain))
        self.assertTrue(any("底层控件 nsh_core::prelude::view()" in f for f in failures), failures)
        domain = DOMAIN.replace("use ely_nsh_base::{button, h_stack};", "use nsh_core::prelude::{view as row};")
        failures = ci.check_composition(self.found(domain=domain))
        self.assertTrue(any("导入底层控件" in f for f in failures), failures)

    def test_handler_makes_component_interactive(self):
        rogue = '''//! 0002 Rogue: a pressable view.
#[component]
pub fn Rogue(props: RogueProps) -> impl IntoElement {
    view().on_press(|| {})
}
'''
        found = [component(Path("crates/ely-base/src/styled/rogue.rs"), rogue)]
        self.assertTrue(found[0].interactive)
        self.assertEqual(len(ci.check_access(found)), 4)

    def test_number_in_wrong_crate(self):
        failures = ci.check_composition([component(Path("crates/ely-finance/src/button.rs"), BASE)])
        self.assertTrue(any("不应在 ely-finance" in f for f in failures), failures)

    def test_domain_dependency(self):
        finance = str(source.CRATES / "ely-finance" / "Cargo.toml")
        scan = str(source.ROOT / "tools" / "scan" / "Cargo.toml")
        packages = [{"name": "ely-nsh-finance", "manifest_path": finance,
                     "dependencies": [{"name": "nsh-base", "kind": None}, {"name": "nsh-testing", "kind": "dev"}]},
                    {"name": "ely-scan", "manifest_path": scan, "dependencies": [{"name": "syn", "kind": None}]}]
        self.assertEqual(ci.check_dependencies(packages), ["ely-nsh-finance 依赖 nsh-base"])

    def test_hardcoded_literals(self):
        lines = ["view().bg(rgb(0xff0000))", "view().w(px(12.0))", "view().p_4()", "view().rounded_md()",
                 "view().duration(200.0)", "x.timing(1.0, 300.0, easing)", "view().w(px(0.0))  // px(4.0)",
                 "view().bg(nsh_core::prelude::rgba(255, 0, 0, 1))", "let c = Hsla { h: 0.0 };",
                 "view().w(nsh_core::prelude::px(4.0))"]
        self.assertEqual(scan(ci.check_hardcoded, lines, ".rs"), ["1", "1", "2", "3", "4", "5", "6", "8", "9", "10"])

    def test_access_gaps(self):
        base = BASE.replace("nsh_base::button()", "view()").replace("touch_slop(size)", "size")
        base = base.replace("pub label:", "pub title:")
        failures = ci.check_access([component(BUTTON, base)])
        self.assertEqual([f.rsplit("缺 ", 1)[1] for f in failures], ["role", "label", "键盘", "44pt 触控目标"])

    def test_access_through_a_behavior_module(self):
        knob = BASE.replace("nsh_base::button()", "canvas()")
        knob = knob.replace("pub label:", "pub title:").replace("#[component]", "use crate::behavior::dial::Dial;\n#[component]")
        failures = ci.check_access([component(BUTTON, knob)])
        self.assertEqual([f.rsplit("缺 ", 1)[1] for f in failures], [])

    def test_domain_without_accessible_base(self):
        base = BASE.replace("touch_slop(size)", "size")
        failures = ci.check_access(self.found(base=base))
        self.assertTrue(any("Bar 缺 role" in f for f in failures), failures)

    def test_props(self):
        extra = "".join(f"    pub extra{n}: Prop<u32>,\n" for n in range(5))
        base = BASE.replace("    pub disabled: Prop<bool>,\n", "    pub disabled: Prop<bool>,\n    pub dashed: Prop<bool>,\n"
                            + extra)
        base = base.replace("    #[default]\n    Outline,\n    Primary,", "    Outline,\n    #[default]\n    Primary,")
        base = base.replace("Prop<ButtonVariant>", "Prop<OtherVariant>").replace("Prop<Size>", "Prop<u8>")
        failures = ci.check_props([component(BUTTON, base)])
        self.assertEqual(len(failures), 5, failures)

    def test_lints(self):
        lines = ["animate_layout(LayoutAnimation::SPRING);", "requestAnimationFrame(tick);",
                 "const frame = 1000 / 60;", "<View class=\"transition-all\" />", "const ok = 600;"]
        self.assertEqual(sorted(scan(ci.check_lints, lines, ".tsx")), ["1", "2", "3", "4"])

    def test_frame_callbacks(self):
        once = ["request_animation_frame(move |_| done.set(true));"]
        self.assertEqual(scan(ci.check_lints, once, ".rs"), [])
        self.assertEqual(scan(ci.check_lints, ["requestAnimationFrame(() => setDone(true));"], ".tsx"), [])
        self.assertEqual(scan(ci.check_lints, once * 2, ".rs"), ["1", "2"])

    def test_report_lists_every_item_and_the_failures(self):
        results = [ci.Result(n, ["0001 Button 缺 ios 快照"] if n == 4 else []) for n in range(1, 11)]
        text = ci.markdown(results, [], "abc1234")
        self.assertIn("`abc1234`", text)
        self.assertIn("| 4 | 每个组件有 demo、单测与六 target 快照 | FAIL | 1 |", text)
        self.assertIn("| §9 | lint：布局动画、每帧写 signal、写死帧率 | PASS | 0 |", text)
        self.assertEqual(text.count("| PASS |"), 10)
        self.assertIn("## 4 每个组件有 demo、单测与六 target 快照\n\n- 0001 Button 缺 ios 快照\n", text)


if __name__ == "__main__":
    unittest.main()
