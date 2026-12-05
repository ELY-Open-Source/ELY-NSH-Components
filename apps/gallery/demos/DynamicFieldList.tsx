import { signal, View } from "nsh";
import { DynamicFieldList } from "ely-nsh";

export default function DynamicFieldListDemo() {
  const v = signal(["Mara Linden", "Tomas Reyes"]);
  return (
    <View class="w-full max-w-[480px]">
      <DynamicFieldList label="Collaborators" value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
