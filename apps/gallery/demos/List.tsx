import { View } from "nsh";
import { List } from "ely-nsh";

const items = ["Warm bus", "Tape crush", "Wide room", "Dry vocal", "Hard limit"].map((title, i) => ({ title, value: String(i + 1).padStart(2, "0") }));

export default function ListDemo() {
  return (
    <View class="h-72 w-[320px] max-w-full">
      <List label="Presets" items={items} />
    </View>
  );
}
