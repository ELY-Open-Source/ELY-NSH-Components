import { signal, View } from "nsh";
import { SegmentedControl } from "ely-nsh";

export default function SegmentedControlDemo() {
  const v = signal("1/16");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <SegmentedControl label="Division" options={["1/4", "1/8", "1/16", "1/32"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
