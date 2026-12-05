import { signal, View } from "nsh";
import { ListBox } from "ely-nsh";

export default function ListBoxDemo() {
  const v = signal("Static");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ListBox label="Track" variant="numbered" options={["Night Drive", "Low Tide", "Static", "Copper Line", "Afterglow", "Slow Burn"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
