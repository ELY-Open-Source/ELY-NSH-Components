import { signal, View } from "nsh";
import { SideBar } from "ely-nsh";

const groups: [string, string[]][] = [["Record", ["Takes", "Inputs", "Monitors"]], ["Mix", ["Faders", "Buses", "Master"]]];
const items = groups.flatMap(([group, labels]) => labels.map((label) => ({ href: `#${label.toLowerCase()}`, label, group })));

export default function SideBarDemo() {
  const at = signal("#takes");
  return (
    <View class="w-full max-w-[280px]" style={{ height: 420 }}>
      <SideBar label="Session" items={items} value={at()} onOpen={({ href }) => at.set(href)} />
    </View>
  );
}
