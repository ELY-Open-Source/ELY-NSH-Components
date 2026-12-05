import { signal, View } from "nsh";
import { TextArea } from "ely-nsh";

export default function TextAreas() {
  const value = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <TextArea label="Notes" placeholder="Kick sidechained to bass" maxLength={120} value={value()} onChange={({ value: v }) => value.set(v)} />
    </View>
  );
}
