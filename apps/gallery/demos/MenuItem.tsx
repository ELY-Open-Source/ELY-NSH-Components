import { keymap, signal, Text, View } from "nsh";
import { MenuItem } from "ely-nsh";

export default function MenuItemDemo() {
  const snap = signal(true), copies = signal(1);
  const duplicate = () => copies.set(copies() + 1);
  const rename = () => snap.set(!snap());
  keymap.bind({ "mod+d": duplicate, "mod+r": rename }, { when: "notEditing" });
  return (
    <View class="w-full max-w-[320px] gap-1">
      <MenuItem text="Duplicate" shortcut={keymap.label("mod+d")} onSelect={duplicate} />
      <MenuItem text="Rename" shortcut={keymap.label("mod+r")} checked={snap()} onSelect={rename} />
      <MenuItem text="Delete" disabled={true} />
      <Text class="px-3 pt-3 font-mono text-sm text-muted-foreground">{String(copies()).padStart(2, "0")}</Text>
    </View>
  );
}
