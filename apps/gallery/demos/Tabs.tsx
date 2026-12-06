import { signal, View } from "nsh";
import { Tabs, Text } from "ely-nsh";

const labels = ["Levels", "Routing", "Effects", "Notes"];
const panels = ["Peak and RMS levels per channel", "Inputs and outputs per channel", "Insert effects in signal order", "Session notes for the mix engineer"];
const items = labels.map((label) => ({ id: label.toLowerCase(), label }));

export default function TabsDemo() {
  const at = signal("levels");
  return (
    <View class="w-full max-w-[640px]">
      <Tabs label="Channel view" items={items} value={at()} onChange={({ value }) => at.set(value)}>
        <Text text={panels[items.findIndex((i) => i.id === at())]} />
      </Tabs>
    </View>
  );
}
