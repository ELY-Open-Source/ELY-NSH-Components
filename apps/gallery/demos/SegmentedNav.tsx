import { signal, View } from "nsh";
import { SegmentedNav, Text } from "ely-nsh";

const labels = ["Mono", "Stereo", "Surround"];
const panels = ["One channel through the center", "Two channels left and right", "Three or more channels around you"];
const items = labels.map((label) => ({ id: label.toLowerCase(), label }));

export default function SegmentedNavDemo() {
  const at = signal("stereo");
  return (
    <View class="w-full max-w-[480px]">
      <SegmentedNav label="Channel mode" items={items} value={at()} onChange={({ value }) => at.set(value)}>
        <Text text={panels[items.findIndex((i) => i.id === at())]} />
      </SegmentedNav>
    </View>
  );
}
