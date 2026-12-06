import { signal, View } from "nsh";
import { AppSwitcher } from "ely-nsh";

const items = ["Mixer", "Sampler", "Sequencer", "Tuner", "Recorder", "Library"].map((label) => ({ id: label.toLowerCase(), label }));

export default function AppSwitcherDemo() {
  const at = signal("mixer");
  return (
    <View class="w-full max-w-[480px]">
      <AppSwitcher items={items} value={at()} onSelect={({ value }) => at.set(value)} />
    </View>
  );
}
