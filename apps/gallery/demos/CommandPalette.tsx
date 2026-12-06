import { signal, View } from "nsh";
import { Button, CommandPalette } from "ely-nsh";

const groups: [string, string[]][] = [
  ["Session", ["Record take", "Bounce mix", "Add track", "Export stems"]],
  ["Mixer", ["Solo channel", "Mute channel", "Open mixer", "Set gain"]],
];
const items = groups.flatMap(([group, labels]) => labels.map((label) => ({ id: label, label, group })));

export default function CommandPaletteDemo() {
  const open = signal(false);
  return (
    <View class="w-full max-w-[320px]">
      <Button label="Commands" onPress={() => open.set(true)} />
      <CommandPalette open={open()} label="Command palette" items={items} onSelect={() => open.set(false)} onClose={() => open.set(false)} />
    </View>
  );
}
