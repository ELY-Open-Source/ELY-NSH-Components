import { signal, View } from "nsh";
import { TabBar } from "ely-nsh";

const items = ["Tracks", "Mixer", "Library", "Settings"].map((label) => ({ href: `#${label.toLowerCase()}`, label, group: "" }));

export default function TabBarDemo() {
  const at = signal("#tracks");
  return (
    <View class="w-full max-w-[480px]">
      <TabBar label="Main tabs" items={items} value={at()} onOpen={({ href }) => at.set(href)} />
    </View>
  );
}
