import { signal, View } from "nsh";
import { MultiSelect } from "ely-nsh";

export default function MultiSelectDemo() {
  const v = signal(["Reverb", "Delay"]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <MultiSelect label="Effects" options={["Reverb", "Delay", "Chorus", "Phaser", "Distortion", "Filter"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
