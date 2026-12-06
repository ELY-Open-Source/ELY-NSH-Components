import { signal, View } from "nsh";
import { Button, Spotlight } from "ely-nsh";

const items = ["Night drive", "Low tide", "Kick take 3", "Lead synth", "Warm bus", "Tape crush"].map((label) => ({ id: label, label, group: "" }));

export default function SpotlightDemo() {
  const open = signal(false);
  return (
    <View class="w-full max-w-[320px]">
      <Button label="Search" onPress={() => open.set(true)} />
      <Spotlight open={open()} label="Search" items={items} onSelect={() => open.set(false)} onClose={() => open.set(false)} />
    </View>
  );
}
