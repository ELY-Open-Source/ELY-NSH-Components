import { signal, View } from "nsh";
import { KeyValueEditor } from "ely-nsh";

export default function KeyValueEditorDemo() {
  const v = signal(["tempo", "120", "key", "Am"]);
  return (
    <View class="w-full max-w-[560px]">
      <KeyValueEditor label="Session metadata" value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
