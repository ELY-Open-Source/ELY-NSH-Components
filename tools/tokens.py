"""Generate code, themes, docs and fonts from style/tokens.json.
usage: python tools/tokens.py            # tokens.rs, themes.rs, themes/*.json, docs/style-spec.md
       python tools/tokens.py --fonts    # also the woff2 fonts in crates/ely-base/assets/fonts
       python tools/tokens.py --check    # fail when a generated file is stale
"""
import hashlib
import io
import json
import re
import sys
import urllib.request
from pathlib import Path

from contrast import MINIMUM, adjust, contrast, failures, rotate

ROOT = Path(__file__).resolve().parent.parent
TOKENS = ROOT / "style" / "tokens.json"
COPY = ROOT / "style" / "spec-copy.json"
RUST = ROOT / "crates" / "ely-base" / "src" / "tokens.rs"
THEMES_RS = ROOT / "crates" / "ely-base" / "src" / "themes.rs"
THEMES = ROOT / "themes"
BASE_THEMES = ROOT / "crates" / "ely-base" / "themes"
SPEC = ROOT / "docs" / "style-spec.md"
FONTS = ROOT / "crates" / "ely-base" / "assets" / "fonts"

FONTS_COMMIT = "1179807583d55291a13604e30b6affd988d08bb4"
FONT_SOURCES = {
    "Doto[ROND,wght].ttf": ("ofl/doto/Doto%5BROND,wght%5D.ttf", "6f4fe7d37853b91df3698daa84cde2dbe1c9695d88c986e6510134910337d426"),
    "Inter[opsz,wght].ttf": ("ofl/inter/Inter%5Bopsz,wght%5D.ttf", "29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031"),
    "JetBrainsMono[wght].ttf": ("ofl/jetbrainsmono/JetBrainsMono%5Bwght%5D.ttf", "48715a42ec242c21e9f02692891e147d022299a52e48d5e413e1a942193ffeda"),
    "OFL-Doto.txt": ("ofl/doto/OFL.txt", "26a7b58bdba6cda8a78ca6e8b3791d8013b8abc6d5e6519f84193893aee02020"),
    "OFL-Inter.txt": ("ofl/inter/OFL.txt", "5b9321a4298cfeb6b34354164a1c3afc3db114569984c502b9b35d988fd58c57"),
    "OFL-JetBrainsMono.txt": ("ofl/jetbrainsmono/OFL.txt", "b2fe5e8987594e9ffd1d2ca52a2f5d73eb8335243893c5d6254b5ad69269591d"),
}
UNICODES = [*range(0x20, 0x7F), *range(0xA0, 0x180), *range(0x2010, 0x2070), 0x20AC, *range(0x2190, 0x2200),
            *range(0x2200, 0x2300), *range(0x2300, 0x2400), *range(0x25A0, 0x2600), 0x2713, 0x2715, 0x2717]
WEIGHT_NAMES = {400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold", 900: "Black"}


def load():
    tokens = json.loads(TOKENS.read_text(encoding="utf-8"))
    validate(tokens)
    return tokens


def leaves(node, path=()):
    if isinstance(node, dict) and "value" in node:
        yield path, node
    elif isinstance(node, dict):
        for key, child in node.items():
            yield from leaves(child, path + (key,))


def validate(tokens):
    rules = tokens["rules"]
    for key, rule in rules.items():
        check_source(("rules", key), rule["source"])
    for path, tok in leaves({k: v for k, v in tokens.items() if k not in ("meta", "rules")}):
        check_source(path, tok["source"])
        if "rule" in tok and tok["rule"] not in rules:
            raise ValueError(f"{'.'.join(path)}: unknown rule {tok['rule']}")
    for name, role in tokens["roles"].items():
        for mode in ("value", "dark"):
            if role[mode] not in tokens["color"]:
                raise ValueError(f"roles.{name}.{mode}: unknown color {role[mode]}")
    base = palette(tokens, 0)
    for name, tok in tokens["color"].items():
        if base[name] != tok["value"]:
            raise ValueError(f"color.{name}: stored {tok['value']}, derived {base[name]}")
    for theme in tokens["themes"]:
        found = failures(theme_vars(tokens, theme), tokens["contrast"])
        if found:
            raise ValueError(f"theme {theme}: " + "; ".join(found))


def palette(tokens, degrees):
    """Every color of the theme turned `degrees` from the base hue (R17), derived colors per R14/R15."""
    colors = {}
    for name, tok in tokens["color"].items():
        if "from" not in tok:
            colors[name] = rotate(tok["value"], degrees) if tok.get("hue") == "theme" and degrees else tok["value"]
    for name, tok in tokens["color"].items():
        if "from" in tok:
            start = tokens["color"][tok["from"]]["value"]
            if tok["hue"] == "theme" and degrees:
                start = rotate(start, degrees)
            minimum = MINIMUM["text" if tok["rule"] == "R14" else "graphic"]
            colors[name] = adjust(start, colors[tok["background"]], minimum)
    return colors


def theme_vars(tokens, theme):
    hues = [t["value"] for t in tokens["themes"].values()]
    colors = palette(tokens, tokens["themes"][theme]["value"] - hues[0])
    font = tokens["font"]
    return {
        "theme": {"radius": f"{tokens['radius']['standard']['value']}px",
                  **{f"font-{role}": font[key]["value"]["family"] for role, key in (("sans", "grotesk"), ("mono", "mono"), ("dot", "dot"))}},
        **{mode: on_fill(tokens, colors, {name: colors[role[key]] for name, role in tokens["roles"].items()}, key)
           for mode, key in (("light", "value"), ("dark", "dark"))},
    }


def on_fill(tokens, colors, roles, key):
    """R16: text on a colored fill takes its own color or the alternate, else the fill moves away from it."""
    for name, role in tokens["roles"].items():
        if "on" not in role:
            continue
        fill, own = roles[role["on"]], colors[role[key]]
        choice = next((c for c in (own, colors[role["alternate"]]) if contrast(c, fill) >= MINIMUM["text"]), None)
        if choice is None:
            roles[role["on"]] = adjust(fill, own, MINIMUM["text"])
            choice = own
        roles[name] = choice
    return roles


def themes(tokens):
    files = {}
    for theme in tokens["themes"]:
        text = dump({"cssVars": theme_vars(tokens, theme)})
        files[THEMES / f"{theme}.json"] = text
        files[BASE_THEMES / f"{theme}.json"] = text
    files[THEMES / "index.json"] = dump([{"id": k, "name": t["name"], "zh": t["zh"], "hue": t["value"]}
                                         for k, t in tokens["themes"].items()])
    return files


def themes_rs(tokens):
    out = ["//! Generated by `tools/tokens.py` from `style/tokens.json`; do not edit.", "",
           "/// A theme file of `themes/`, compiled in.", "pub(crate) struct ThemeFile {",
           "    pub(crate) id: &'static str,", "    pub(crate) name: &'static str,", "    pub(crate) zh: &'static str,",
           "    pub(crate) hue: f32,", "    pub(crate) json: &'static str,", "}", "",
           "/// The ten themes, in order.", "pub(crate) const THEMES: &[ThemeFile] = &["]
    out += [f'    ThemeFile {{ id: "{k}", name: "{t["name"]}", zh: "{t["zh"]}", hue: {t["value"]:.1f}, '
            f'json: include_str!("../themes/{k}.json") }},' for k, t in tokens["themes"].items()]
    out += ["];", ""]
    for kind in MINIMUM:
        out += [f"/// The {kind} contrast pairs (foreground, background) and their minimum.",
                f"pub(crate) const {kind.upper()}: (&[(&str, &str)], f32) = (", "    &["]
        out += [f'        ("{fg}", "{bg}"),' for fg, bg in tokens["contrast"][kind]]
        out += ["    ],", f"    {MINIMUM[kind]:.1f},", ");", ""]
    return "\n".join(out)


def dump(value):
    return json.dumps(value, ensure_ascii=False, indent=1) + "\n"


def check_source(path, source):
    if not source or not all(isinstance(s.get("image"), int) and 1 <= s["image"] <= 10 and s.get("at") for s in source):
        raise ValueError(f"{'.'.join(path)}: every source needs an image 1-10 and a position")


def const(name):
    return re.sub(r"[^A-Z0-9]", "_", name.upper())


def fn_name(role):
    return re.sub(r"[^a-z0-9]", "_", role.removeprefix("ely-"))


def weights(font):
    value = font["value"]
    return value.get("weights") or [value["axes"]["wght"]]


def pt(value):
    return f"px({float(value)!r} * SCALE)"


def rust(tokens):
    font = tokens["font"]
    families = {key: font[key]["value"]["family"] for key in ("dot", "grotesk", "mono")}
    out = ["//! Generated by `tools/tokens.py` from `style/tokens.json`; do not edit.", "",
           "use nsh_core::prelude::{AdaptiveColor, Easing, Points, StepPosition, px};", "",
           "/// The factor every size token is built at: `ELY_SCALE` at build time, 1 to 3, 1 when unset (`build.rs`).",
           'pub const SCALE: f32 = include!(concat!(env!("OUT_DIR"), "/scale.rs"));', ""]
    out += ["/// Font families; CJK falls back to the system font (R13).", "pub mod font {"]
    for k, v in families.items():
        out += [f"    /// {cite(font[k])}", f'    pub const {const(k)}: &str = "{v}";']
    out += ["}", "",
            "/// A text style of the type scale; `tracking` is in em.",
            "#[derive(Clone, Copy, Debug)]",
            "pub struct TypeStyle {", "    /// The family list.", "    pub font: &'static str,", "    /// The weight, 100–900.",
            "    pub weight: u16,", "    /// The font size.", "    pub size: Points,", "    /// The line height (R2).",
            "    pub line_height: Points,", "    /// Letter spacing in em.", "    pub tracking: f32,",
            "    /// Upper case.", "    pub upper: bool,", "}", "",
            "/// The type scale.", "pub mod text {", "    use super::*;"]
    for name, tok in tokens["type"].items():
        v = tok["value"]
        out.append(f"    /// {cite(tok)}")
        out.append(f"    pub const {const(name)}: TypeStyle = TypeStyle {{ font: font::{const(v['font'])}, "
                   f"weight: {v.get('weight', weights(font[v['font']])[0])}, size: {pt(v['size'])}, line_height: {pt(v['lineHeight'])}, "
                   f"tracking: {float(v.get('tracking', 0))!r}, upper: {'true' if v.get('case') == 'upper' else 'false'} }};")
    out.append("}")
    for group, doc in (("space", "Spacing steps."), ("size", "Control, icon and touch sizes."),
                       ("radius", "Corner radii."), ("stroke", "Stroke widths.")):
        out += ["", f"/// {doc}", f"pub mod {group} {{", "    use super::*;"]
        for k, t in tokens[group].items():
            out += [f"    /// {cite(t)}", f"    pub const {('S' if group == 'space' else '') + const(k)}: Points = {pt(t['value'])};"]
        out.append("}")
    icon, dot, hatch = tokens["icon"], tokens["dot"], tokens["hatch"]
    out += ["", "/// The icon grid.", "pub mod icon {", "    use super::*;",
            f"    /// {cite(icon['grid'])}",
            f"    pub const GRID: Points = {pt(icon['grid']['value'])};",
            "    /// The grid the glyph paths are drawn on; it stays 24 whatever `SCALE` is.",
            f"    pub const PATH_GRID: f32 = {float(icon['grid']['value'])!r};",
            f"    /// {cite(icon['live'])}",
            f"    pub const LIVE: Points = {pt(icon['live']['value'])};",
            f"    /// {cite(icon['indicator'])}",
            f"    pub const INDICATOR: Points = {pt(icon['indicator']['value']['size'])};", "}",
            "", "/// Dot matrices.", "pub mod dot {", "    use super::*;",
            f"    /// {cite(dot['pitch'])}",
            f"    pub const PITCH: Points = {pt(dot['pitch']['value'])};",
            f"    /// {cite(dot['diameter'])}",
            f"    pub const DIAMETER: Points = {pt(dot['diameter']['value'])};", "}",
            "", "/// Hatch fills.", "pub mod hatch {", "    use super::*;",
            f"    /// {cite(hatch['angle'])}",
            f"    pub const ANGLE_DEGREES: f32 = {float(hatch['angle']['value'])!r};",
            f"    /// {cite(hatch['pitch'])}",
            f"    pub const PITCH: Points = {pt(hatch['pitch']['value'])};",
            f"    /// {cite(hatch['stroke'])}",
            f"    pub const STROKE: Points = {pt(hatch['stroke']['value'])};", "}"]
    dial, scope = tokens["dial"], tokens["scope"]
    out += ["", "/// Knobs and faders.", "pub mod dial {", "    use super::*;",
            f"    /// {cite(dial['sweep'])}",
            f"    pub const SWEEP_DEGREES: f32 = {float(dial['sweep']['value'])!r};",
            f"    /// {cite(dial['tick'])}",
            f"    pub const TICK_DEGREES: f32 = {float(dial['tick']['value'])!r};",
            f"    /// {cite(dial['travel'])}",
            f"    pub const TRAVEL: Points = {pt(dial['travel']['value'])};", "}",
            "", "/// Scope graticules.", "pub mod scope {",
            f"    /// {cite(scope['columns'])}",
            f"    pub const COLUMNS: u32 = {scope['columns']['value']};",
            f"    /// {cite(scope['rows'])}",
            f"    pub const ROWS: u32 = {scope['rows']['value']};", "}"]
    motion = tokens["motion"]
    out += ["", "/// Durations in milliseconds and easings.", "pub mod motion {", "    use super::*;"]
    for k, t in motion["duration"].items():
        out += [f"    /// {cite(t)}", f"    pub const {const(k)}: f32 = {float(t['value'])!r};"]
    for name, tok in motion["easing"].items():
        v = tok["value"]
        out.append(f"    /// {cite(tok)}")
        if v == "linear":
            out.append(f"    pub const {const(name)}: Easing = Easing::Linear;")
        elif v == "steps":
            out.append(f"    pub const fn {name}(count: u32) -> Easing {{ Easing::Steps(count, StepPosition::JumpEnd) }}")
        else:
            out.append(f"    pub const {const(name)}: Easing = Easing::Bezier({', '.join(repr(float(x)) for x in v)});")
    out.append("}")
    out += ["", "/// Theme colors by role; reading one subscribes to the theme.", "pub mod color {",
            "    use super::*;", "",
            "    fn role(name: &str) -> AdaptiveColor {",
            '        nsh_base::theme().color(name).unwrap_or_else(|| panic!("theme lacks color token `{name}`"))',
            "    }"]
    for name, role in tokens["roles"].items():
        out += ["", f"    /// {role['meaning']}", f"    pub fn {fn_name(name)}() -> AdaptiveColor {{", f'        role("{name}")', "    }"]
    out += ["}", ""]
    return "\n".join(out)


def cite(tok):
    text = "；".join(f"图{s['image']} {s['at']}" for s in tok["source"])
    if "rule" in tok:
        text += f"（{tok['rule']}）"
    if "note" in tok:
        text += f"；底色 {tok['background']}；{tok['note']}"
    return text


def show(value):
    if isinstance(value, dict):
        return "，".join(f"{k} {x if isinstance(x, (str, int, float)) else json.dumps(x, ensure_ascii=False)}" for k, x in value.items())
    if isinstance(value, list):
        return "cubic-bezier(" + ", ".join(str(x) for x in value) + ")"
    return str(value)


def table(group, prefix):
    rows = ["| token | 值 | 来源 |", "|---|---|---|"]
    return "\n".join(rows + [f"| `{prefix}{k}` | {show(t['value'])} | {cite(t)} |" for k, t in group.items()])


def spec(tokens, copy):
    roles = ["| 角色 | 浅色 | 深色 | 用途 | 来源 |", "|---|---|---|---|---|"]
    roles += [f"| `{k}` | {r['value']} | {r['dark']} | {r['meaning']} | {cite(r)} |" for k, r in tokens["roles"].items()]
    rules = ["| 规则 | 内容 | 来源 |", "|---|---|---|"]
    rules += [f"| {k} | {r['text']} | {cite(r)} |" for k, r in tokens["rules"].items()]
    fonts = ["| 字体 | 来源文件 | 授权 | 处理 |", "|---|---|---|---|",
             "| Doto | google/fonts `ofl/doto/Doto[ROND,wght].ttf` | OFL-1.1 | 实例化 ROND 100、wght 900，子集化，转 woff2 |",
             "| Inter | google/fonts `ofl/inter/Inter[opsz,wght].ttf` | OFL-1.1 | 实例化 opsz 32、wght 500/600/700，子集化，各转 woff2 |",
             "| ELY Mono | google/fonts `ofl/jetbrainsmono/JetBrainsMono[wght].ttf` | OFL-1.1 | 实例化 wght 400/500/700；cmap `0` 指向 `zero.zero`；改名 ELY Mono；子集化，各转 woff2 |"]
    parts = [
        "# 风格规范：Orthographic Industrial", "", copy["spec.intro"], "",
        "单位 pt。本文件由 `tools/tokens.py` 从 `style/tokens.json` 与 `style/spec-copy.json` 生成；改 token 只改 `style/tokens.json`。", "",
        "## 颜色", "", copy["spec.color"], "", table(tokens["color"], "color."), "",
        "### 颜色角色", "", copy["spec.roles"], "", "\n".join(roles), "",
        "### 主题", "", copy["spec.themes"], "", "\n".join(theme_rows(tokens)), "",
        "## 字体与排版", "", copy["spec.type"], "", table(tokens["font"], "font."), "", table(tokens["type"], "type."), "",
        "## 间距与尺寸", "", copy["spec.space"], "", table(tokens["space"], "space."), "", table(tokens["size"], "size."), "",
        "## 圆角与描边", "", copy["spec.shape"], "", table(tokens["radius"], "radius."), "", table(tokens["stroke"], "stroke."), "",
        "## 图标、点阵与斜线", "", copy["spec.icon"], "", table(tokens["icon"], "icon."), "", table(tokens["dot"], "dot."), "",
        table(tokens["hatch"], "hatch."), "", table(tokens["dial"], "dial."), "", table(tokens["scope"], "scope."), "",
        "## 动效", "", copy["spec.motion"], "", table(tokens["motion"]["duration"], "motion.duration."), "",
        table(tokens["motion"]["easing"], "motion.easing."), "",
        "## 外推规则", "", copy["spec.extrapolation"], "", "\n".join(rules), "",
        "## 字体授权与打包", "", copy["spec.fonts"], "", "\n".join(fonts), "",
        f"来源固定在 google/fonts 提交 `{FONTS_COMMIT}`，下载后校验 sha256。产物放 `crates/ely-base/assets/fonts/`，"
        "`#[native_module]` 中 `registry.assets(assets!())` 随包分发，六个 target 同一方式（NSH `website/docs/fonts.md` "
        "\"Shipping a font\"，woff2 各平台可读）。同族多字重各一个文件，按字重选面。OFL 全文随字体分发。", ""]
    return "\n".join(parts)


def theme_rows(tokens):
    rows = ["| id | 名称 | 中文名 | 色相 | 画布 浅/深 | 强调 浅/深 | 弱文字 浅/深 | 文件 |", "|---|---|---|---|---|---|---|---|"]
    for key, theme in tokens["themes"].items():
        css = theme_vars(tokens, key)
        pick = lambda role: f"{css['light'][role]} / {css['dark'][role]}"
        rows.append(f"| `{key}` | {theme['name']} | {theme['zh']} | {theme['value']}° | {pick('background')} | {pick('accent')} | "
                    f"{pick('muted-foreground')} | `themes/{key}.json` |")
    return rows


def fetch(name):
    path, digest = FONT_SOURCES[name]
    url = f"https://raw.githubusercontent.com/google/fonts/{FONTS_COMMIT}/{path}"
    data = urllib.request.urlopen(url, timeout=60).read()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"{name}: sha256 mismatch for {url}")
    return data


def name(font, family, weight):
    style = WEIGHT_NAMES[weight]
    legacy = style if weight in (400, 700) else "Regular"
    table = font["name"]
    table.removeNames(nameID=25)
    for i, text in {1: family if legacy != "Regular" or weight == 400 else f"{family} {style}", 2: legacy,
                    3: f"{family.replace(' ', '')}-{style};{FONTS_COMMIT[:7]}", 4: f"{family} {style}",
                    6: f"{family.replace(' ', '')}-{style}", 16: family, 17: style}.items():
        table.setName(text, i, 3, 1, 0x409)
        table.removeNames(nameID=i, platformID=1)


def fonts():
    FONTS.mkdir(parents=True, exist_ok=True)
    for tok in load()["font"].values():
        if "file" in tok["value"]:
            build(tok["value"], weights(tok))
    for name in FONT_SOURCES:
        if name.startswith("OFL-"):
            (FONTS / name).write_bytes(fetch(name))


def build(value, wghts):
    from fontTools import subset
    from fontTools.ttLib import TTFont
    from fontTools.varLib import instancer

    axes = {k: v for k, v in value.get("axes", {}).items() if k != "wght"}
    stem = value["family"].replace(" ", "")
    data = fetch(value["file"])
    for weight in wghts:
        font = instancer.instantiateVariableFont(TTFont(io.BytesIO(data)), {**axes, "wght": weight})
        font["OS/2"].usWeightClass = weight
        if "base" in value:
            for table in font["cmap"].tables:
                if 0x30 in table.cmap:
                    table.cmap[0x30] = "zero.zero"
        name(font, value["family"], weight)
        options = subset.Options()
        options.flavor = "woff2"
        options.layout_features = ["*"]
        options.name_IDs = ["*"]
        subsetter = subset.Subsetter(options)
        subsetter.populate(unicodes=UNICODES)
        subsetter.subset(font)
        target = FONTS / f"{stem}-{WEIGHT_NAMES[weight]}.woff2"
        font.flavor = "woff2"
        font.save(target)
        print(f"{target.relative_to(ROOT)} {target.stat().st_size} B")


def outputs(tokens):
    copy = json.loads(COPY.read_text(encoding="utf-8"))
    return {RUST: rust(tokens), THEMES_RS: themes_rs(tokens), SPEC: spec(tokens, copy), **themes(tokens)}


def main():
    tokens = load()
    stale = []
    for path, text in outputs(tokens).items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8", newline="\n")
            print(path.relative_to(ROOT))
    if stale:
        raise SystemExit("stale: " + ", ".join(stale) + " (run python tools/tokens.py)")
    if "--fonts" in sys.argv:
        fonts()


if __name__ == "__main__":
    main()
