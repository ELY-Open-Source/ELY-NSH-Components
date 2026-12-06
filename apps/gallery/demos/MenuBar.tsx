import { View } from "nsh";
import { MenuBar } from "ely-nsh";

const menus: [string, string[]][] = [
  ["File", ["New session", "Open session", "Save", "Export stems", "Close"]],
  ["Edit", ["Undo", "Redo", "Copy take", "Paste take"]],
  ["Track", ["Add track", "Duplicate", "Freeze", "Delete track"]],
  ["View", ["Mixer", "Timeline", "Meters", "Full screen"]],
];
const entry = (label: string, parent = "") => ({ id: `${parent}/${label}`, label, shortcut: "", parent, disabled: false });
const items = menus.flatMap(([menu, labels]) => [entry(menu), ...labels.map((l) => entry(l, `/${menu}`))]);

export default function MenuBarDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <MenuBar label="Session" items={items} />
    </View>
  );
}
