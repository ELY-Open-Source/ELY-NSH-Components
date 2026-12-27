"""The ten acceptance checks of PRD §14 and the §9 lints, run on the sources.
usage: python tools/ci.py [--device] [--report docs/ci-report.md]
"""
import json
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

import compose
import contrast
import manifest as manifests
import omarchy
import perf
import similarity
import snapshots
import tokens
from source import (BASE_CRATE, CATALOG, CRATES, FACADE_CRATE, MANIFEST, PRIMITIVES, ROOT, code, components, crate_of,
                    source_files, snake)

BASE_PKG = "ely-nsh-base"
FACADE_PKG = "ely-nsh-ui"
DOMAIN_DEPENDENCIES = {BASE_PKG, "nsh-core", "log"}
LAST_BASE = 360
MAX_PROPS = 8
SHOWN = 10
STATE_FLAGS = {"disabled", "checked", "selected", "open", "expanded", "pressed", "loading", "required", "read_only", "charging",
               "invalid", "indeterminate", "lit", "current", "playing", "connected", "done", "running", "live", "halted",
               "breached", "frozen", "saved", "verified", "private", "muted", "following", "subscribed", "autoplay",
               "trim", "boost", "pinned", "host", "won", "premium", "alerts", "locked", "called", "contrast", "speech",
               "still"}
TITLES = {
    1: "manifest 条目 2640，与清单差集为空",
    2: "0361–2640 不直接用非基础组件的底层控件",
    3: "结构相似度 > 80% 未合并的组件对为零",
    4: "每个组件有 demo、单测与六 target 快照",
    5: "token 有来源图片，组件代码无硬编码颜色、尺寸、时长",
    6: "全部主题快照，对比度失败为零",
    7: "交互组件有 role、label、键盘，移动端触控 ≥ 44pt",
    8: "测试设备上 60FPS，p95 ≤ 8.33ms，p99 ≤ 11ms",
    9: "props ≤ 8，无控制外观的布尔参数",
    10: "Omarchy 切换五套官方主题 ≤ 500ms",
}

ENUM = re.compile(r"pub enum (\w+Variant) \{(.*?)\n\}", re.S)
IMPORT = re.compile(r"use ely_nsh_base::\{?([^;}]*)\}?;")
BEHAVIOR = CRATES / "ely-base" / "src" / "behavior"
PRIMITIVE_CALL = re.compile(rf"(?<![\w.:])((?:\w+::)*)({'|'.join(PRIMITIVES)})\(")
PRIMITIVE_IMPORT = re.compile(rf"use nsh_core::[^;]*\b(?:{'|'.join(PRIMITIVES)})\b[^;]*;")
HARDCODED = [
    ("颜色", re.compile(r"(?<![\w.])(?:rgb|rgba|hsl|hsla|black|white|opaque_grey|transparent_black|transparent_white)\(")),
    ("颜色", re.compile(r"\b0x[0-9A-Fa-f]{6}(?:[0-9A-Fa-f]{2})?\b|\"#[0-9A-Fa-f]{3,8}\"|\b(?:Hsla|Rgba)\s*(?:\{|::\w+\()")),
    ("尺寸", re.compile(r"(?<![\w.])(?:px|Points)\(\s*-?(?:0*[1-9]\d*(?:\.\d+)?|0*\.\d*[1-9]\d*)\s*\)")),
    ("尺寸", re.compile(r"\.(?:w|h|size|min_w|min_h|max_w|max_h|p|px|py|pt|pr|pb|pl|m|mx|my|mt|mr|mb|ml|gap|gap_x|gap_y|"
                         r"rounded|border|text_size|line_height|top|left|right|bottom|inset)(?:_\d\w*\(|\(\s*-?\d)")),
    ("尺寸", re.compile(r"\.(?:rounded|text|shadow|border)_(?:xs|sm|md|lg|\d?xl)\(")),
    ("时长", re.compile(r"\.(?:duration|delay)\(\s*\d|Duration::from_\w+\(\s*\d|\.timing\([^,()]+,\s*\d")),
]
FRAME = re.compile(r"\b(?:request_animation_frame|requestAnimationFrame)\(")
ONE_SHOT = re.compile(r"\b(?:request_animation_frame|requestAnimationFrame)\(\s*(?:move\s*)?\|[^|]*\||\b(?:request_animation_frame|requestAnimationFrame)\(\s*\(?[\w\s,]*\)?\s*=>")
LINTS = [
    ("动画布局属性", re.compile(r"\banimate_layout\(|\bLayoutAnimation\b|\.transition_all\(|\btransition-all\b|"
                          r"transitionProperty:\s*\"all\"")),
    ("写死帧率", re.compile(r"\b(?:60|120|144)\s*(?:\.0)?\s*(?:fps|hz)\b|1000(?:\.0)?\s*/\s*(?:60|120)\b|\b16\.6|\b8\.33|"
                        r"1(?:\.0)?\s*/\s*(?:60|120)(?:\.0)?\b", re.I)),
]


@dataclass
class Result:
    number: int
    failures: list


def check_manifest(catalog, manifest):
    if manifest is None:
        return ["manifest.json 不存在"]
    expected = {(e["number"], e["name"]) for e in catalog}
    actual = {(e.get("number"), e.get("name")) for e in manifest}
    failures = [] if len(manifest) == len(catalog) else [f"条目数 {len(manifest)}，应为 {len(catalog)}"]
    failures += [f"缺 {n} {name}" for n, name in sorted(expected - actual)]
    failures += [f"多 {n} {name}" for n, name in sorted(actual - expected)]
    return failures


def check_fresh(catalog, found):
    if failures := manifests.check_catalog(found, catalog):
        return failures
    try:
        outputs = manifests.outputs()
    except ValueError as error:
        return [f"manifest 无法生成：{error}"]
    stale = [f"{manifests.rel(path)} 过期：python tools/manifest.py" for path in manifests.stale(outputs)]
    _, copy_failures = compose.validate_copy()
    return stale + [f"领域文案不可覆盖：{f}" for f in copy_failures]


def check_similar(found):
    names = {c.number: c.name for c in found}
    trees, errors = similarity.scan(found)
    return errors + [f"{a:04} {names[a]} ~ {b:04} {names[b]}: {score:.2f}"
                     for a, b, score in similarity.similar(similarity.profiles(trees))]


def check_coverage(manifest, index):
    if manifest is None:
        return ["manifest.json 不存在"]
    missing = [r for r in manifest if not r["demo"] or not r["test"]]
    failures = [f"{len(missing)} 个组件缺 demo 或单测"] if missing else []
    failures += [f"{r['number']} {r['name']} 缺 {'、'.join(k for k in ('demo', 'test') if not r[k])}" for r in missing]
    return failures + snapshots.missing(manifest, index)[0]


def check_themes(manifest, index):
    """Every page shot on the web in every theme, light and dark, and no theme below its contrast minimum (A9)."""
    if manifest is None:
        return ["manifest.json 不存在"]
    pairs = json.loads((ROOT / "style" / "tokens.json").read_text(encoding="utf-8"))["contrast"]
    failures = []
    for path in sorted((ROOT / "themes").glob("*.json")):
        if path.name != "index.json":
            css = json.loads(path.read_text(encoding="utf-8"))["cssVars"]
            failures += [f"{path.name}: {f}" for f in contrast.failures(css, pairs)]
    return failures + snapshots.missing(manifest, index)[1]


# The 100,000-row fast scrolls PRD §14 item 8 names; each device must measure both.
REQUIRED = ("0141 DataTable scroll 100k", "0146 List index scroll 100k")


def check_perf(manifest, results=perf.RESULTS, declared=None):
    """Each test device measures every scenario the perf tests declare, the two 100k scrolls among them, and each passes;
    a result no test declares any more is stale and does not count."""
    if manifest is None:
        return ["manifest.json 不存在"]
    declared = perf.scenarios("perf") if declared is None else declared
    named = {(r["number"], r["name"]) for r in manifest if not r["aliasOf"]}
    covered = {tuple(n.split()[:2]) for n in declared}
    failures = [f"{n} {m} 无帧测场景" for n, m in sorted(named - covered)]
    for device in perf.DEVICES:
        path = results / f"{device}.json"
        if not path.exists():
            failures.append(f"{device} 无帧测报告")
            continue
        scenarios = json.loads(path.read_text(encoding="utf-8"))["scenarios"]
        names = {s["name"] for s in scenarios}
        failures += [f"{device} {s['name']}: 编号与名称不对应主组件" for s in scenarios
                     if tuple(s["name"].split()[:2]) not in named]
        if stale := [s["name"] for s in scenarios if s["name"] not in declared]:
            failures.append(f"{device} {len(stale)} 个结果不对应现有场景，首个 {stale[0]}")
        failures += [f"{device} 缺必测场景 {n}" for n in REQUIRED if n not in names]
        if missing := [n for n in declared if n not in names]:
            failures.append(f"{device} 缺 {len(missing)} 个场景的帧测，首个 {missing[0]}")
        failures += [f"{device} {perf.describe(s)}" for s in scenarios if s["name"] in declared and not perf.passes(s)]
    return failures


def check_omarchy(path=omarchy.RESULT):
    """The Omarchy run of `tools/omarchy.py` (T65) passes."""
    if not path.exists():
        return [f"无 Omarchy 主题切换记录 {path.name}"]
    return omarchy.failures(json.loads(path.read_text(encoding="utf-8")))


def metadata():
    out = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT, check=True,
                         capture_output=True, text=True).stdout
    return json.loads(out)["packages"]


def check_dependencies(packages):
    failures = []
    for package in packages:
        if package["name"] in (BASE_PKG, FACADE_PKG) or not Path(package["manifest_path"]).is_relative_to(CRATES):
            continue
        for dep in package["dependencies"]:
            if dep["kind"] is None and dep["name"] not in DOMAIN_DEPENDENCIES:
                failures.append(f"{package['name']} 依赖 {dep['name']}")
    return failures


def check_composition(found):
    failures = []
    for c in found:
        base = crate_of(c.path) == BASE_CRATE
        if (c.number <= LAST_BASE) != base:
            failures.append(f"{c.path.name}: {c.number:04} 不应在 {crate_of(c.path)}")
        if base:
            continue
        imported = {name.strip() for group in IMPORT.findall(c.source) for name in group.split(",")}
        for n, line in code(c.source):
            if re.search(r"\bnsh_base\b", line):
                failures.append(f"{c.path.name}:{n}: 使用 nsh_base")
            if PRIMITIVE_IMPORT.search(line):
                failures.append(f"{c.path.name}:{n}: 导入底层控件")
            for path, name in PRIMITIVE_CALL.findall(line):
                if path.startswith("ely_nsh_base::") or (not path and name in imported):
                    continue
                failures.append(f"{c.path.name}:{n}: 底层控件 {path}{name}()")
    return failures


def check_hardcoded(paths):
    failures = []
    for path in paths:
        for n, line in code(path.read_text(encoding="utf-8"), path.suffix):
            for kind, pattern in HARDCODED:
                if pattern.search(line):
                    failures.append(f"{path.name}:{n}: 硬编码{kind}: {line.strip()}")
    return failures


def check_sources():
    try:
        tokens.validate(tokens.load())
    except ValueError as error:
        return [f"style/tokens.json: {error}"]
    return []


def check_access(found):
    base, grown = set(), True
    while grown:
        more = {snake(c.name) for c in found if crate_of(c.path) == BASE_CRATE and c.interactive and access(c, base) == []}
        grown, base = more > base, more
    failures = []
    for c in found:
        if c.interactive:
            failures += [f"{c.path.name}: {c.number:04} {c.name} 缺 {what}" for what in access(c, base)]
    return failures


def access(c, accessible_base):
    """What `c` lacks of role, label, keyboard and touch target; composing an accessible base control covers all."""
    if any(re.search(rf"(?<![\w.:]){name}\(", c.source) for name in accessible_base):
        return []
    text = c.source + "".join(module.read_text(encoding="utf-8") for module in behaviors(c.source))
    native = bool(re.search(r"\bnsh_base::", text))
    names = {name for name, _ in c.props}
    lacks = []
    if not native and ".role(" not in text:
        lacks.append("role")
    if "label" not in names and ".label(" not in text and ".accessibility_label(" not in text:
        lacks.append("label")
    if not native and "on_key" not in text:
        lacks.append("键盘")
    if not any(f"{name}(" in text for name in ("touch_slop", "touch_height", "touch_min")):
        lacks.append("44pt 触控目标")
    return lacks


def behaviors(text):
    """The unstyled behavior modules `text` uses, whose role, keys and touch handling count as its own."""
    return [BEHAVIOR / f"{name}.rs" for name in sorted(set(re.findall(r"\bbehavior::(\w+)", text)))]


def check_props(found):
    failures = []
    for c in found:
        if len(c.props) > MAX_PROPS:
            failures.append(f"{c.path.name}: {c.name} 有 {len(c.props)} 个 props")
        for name, kind in c.props:
            kind = kind.strip()
            if kind == "Prop<bool>" and name not in STATE_FLAGS:
                failures.append(f"{c.path.name}: {c.name}.{name} 是布尔外观参数")
            if name == "variant" and kind != f"Prop<{c.name}Variant>":
                failures.append(f"{c.path.name}: {c.name}.variant 类型 {kind}，应为 Prop<{c.name}Variant>")
            if name == "size" and kind != "Prop<Size>":
                failures.append(f"{c.path.name}: {c.name}.size 类型 {kind}，应为 Prop<Size>")
        for enum, body in ENUM.findall(c.source):
            first = re.search(r"((?:\s*(?:///.*|#\[[^\]]*\]))*)\s*([A-Z]\w*),", body)
            if not first or "#[default]" not in first[1]:
                failures.append(f"{c.path.name}: {enum} 的零值不是默认值")
    return failures


def check_lints(paths):
    """Line patterns of LINTS, and frame callbacks that can run every frame: one passed by name, or any in a file that
    requests frames more than once; a single inline closure runs once."""
    failures = []
    for path in paths:
        lines = list(code(path.read_text(encoding="utf-8"), path.suffix))
        frames = [(n, line) for n, line in lines if FRAME.search(line)]
        for n, line in lines:
            for kind, pattern in LINTS:
                if pattern.search(line):
                    failures.append(f"{path.name}:{n}: {kind}: {line.strip()}")
        failures += [f"{path.name}:{n}: 每帧写 signal: {line.strip()}" for n, line in frames
                     if len(frames) > 1 or not ONE_SHOT.search(line)]
    return failures


def app_files():
    return [p for p in sorted([*ROOT.glob("*.tsx"), *ROOT.glob("gallery/**/*.ts*")]) if not p.name.endswith(".test.tsx") and "samples" not in p.parts]


def run():
    catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8")) if MANIFEST.exists() else None
    index = json.loads(snapshots.INDEX.read_text(encoding="utf-8")) if snapshots.INDEX.exists() else {}
    found = components()
    results = [
        Result(1, check_manifest(catalog, manifest) + check_fresh(catalog, found)),
        Result(2, check_dependencies(metadata()) + check_composition(found)),
        Result(3, check_similar(found)),
        Result(4, check_coverage(manifest, index)),
        Result(5, check_sources() + check_hardcoded([c.path for c in found])),
        Result(6, check_themes(manifest, index)),
        Result(7, check_access(found)),
        Result(8, check_perf(manifest)),
        Result(9, check_props(found)),
        Result(10, check_omarchy()),
    ]
    return results, check_lints(source_files() + app_files())


# Items measured on the test devices: `--device` exits on them alone, the default run on every other item.
DEVICE = {8, 10}


def exit_code(results, lints, device):
    """3 when an item of the run's kind fails (1 is Python crashing): the device items with `device`, every other item and the lints without."""
    gated = [r for r in results if (r.number in DEVICE) == device]
    return 3 if any(r.failures for r in gated) or (lints and not device) else 0


def report(title, failures):
    print(f"{'PASS' if not failures else 'FAIL'} {title}")
    for failure in failures[:SHOWN]:
        print(f"        {failure}")
    if len(failures) > SHOWN:
        print(f"        …另 {len(failures) - SHOWN} 条")


def markdown(results, lints, commit):
    """The run as Markdown: a table of every item's result and failure count, then each failed item's first failures."""
    rows = [(str(r.number), TITLES[r.number], r.failures) for r in results] + [("§9", "lint：布局动画、每帧写 signal、写死帧率", lints)]
    lines = ["# CI 报告", "", f"`python tools/ci.py` 在提交 `{commit}` 上的结果。", "", "| 项 | 内容 | 结果 | 失败数 |", "|---|---|---|---|"]
    lines += [f"| {n} | {title} | {'FAIL' if failures else 'PASS'} | {len(failures)} |" for n, title, failures in rows]
    for n, title, failures in rows:
        if failures:
            lines += ["", f"## {n} {title}", ""] + [f"- {failure}" for failure in failures[:SHOWN]]
            lines += [f"- …另 {len(failures) - SHOWN} 条"] if len(failures) > SHOWN else []
    return "\n".join(lines) + "\n"


def main():
    results, lints = run()
    if "--report" in sys.argv:
        commit = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True, check=True)
        out = ROOT / sys.argv[sys.argv.index("--report") + 1]
        out.write_text(markdown(results, lints, commit.stdout.strip()), encoding="utf-8", newline="\n")
    for r in results:
        report(f"{r.number:>2} {TITLES[r.number]}", r.failures)
    report("§9 lint：布局动画、每帧写 signal、写死帧率", lints)
    failed = sum(1 for r in results if r.failures) + bool(lints)
    print(f"{failed} 项未通过")
    sys.exit(exit_code(results, lints, "--device" in sys.argv))


if __name__ == "__main__":
    # Redirected output on Windows takes the system code page, which may lack the titles' characters.
    sys.stdout.reconfigure(encoding="utf-8")
    main()
