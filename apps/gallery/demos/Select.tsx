import { signal, View } from "nsh";
import { Select } from "ely-nsh";

export default function SelectDemo() {
  const v = signal("Main out");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Select label="Output" options={["Main out", "Monitors", "Cue", "Headphones"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
