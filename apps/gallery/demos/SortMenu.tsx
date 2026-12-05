import { signal, View } from "nsh";
import { SortMenu } from "ely-nsh";

export default function SortMenuDemo() {
  const v = signal("Newest");
  return (
    <View class="w-full max-w-[480px]">
      <SortMenu options={["Newest", "Oldest", "Name"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
