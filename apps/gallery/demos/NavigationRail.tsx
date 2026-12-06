import { signal, View } from "nsh";
import { NavigationRail } from "ely-nsh";

const items = ["Tracks", "Mixer", "Effects", "Export"].map((label) => ({ href: `#${label.toLowerCase()}`, label, group: "" }));

export default function NavigationRailDemo() {
  const at = signal("#tracks");
  return (
    <View style={{ height: 420 }}>
      <NavigationRail label="Sections" items={items} value={at()} onOpen={({ href }) => at.set(href)} />
    </View>
  );
}
