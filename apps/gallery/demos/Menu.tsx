import { View } from "nsh";
import { Menu } from "ely-nsh";

const top = ["New session", "Open session", "Open recent", "Save", "Export stems", "Close"];
const recent = ["Night drive", "Low tide", "Static", "Copper line"];
const entry = (label: string, parent = "") => ({ id: label, label, shortcut: "", parent, disabled: false });
const items = [...top.map((l) => entry(l)), ...recent.map((l) => entry(l, "Open recent"))];

export default function MenuDemo() {
  return (
    <View class="w-full max-w-[320px]">
      <Menu label="File" items={items} />
    </View>
  );
}
