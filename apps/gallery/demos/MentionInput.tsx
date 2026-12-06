import { signal, View } from "nsh";
import { MentionInput } from "ely-nsh";

export default function MentionInputDemo() {
  const text = signal("");
  return (
    <View class="w-[360px]">
      <MentionInput label="Message" value={text()} options={["Mara", "Tomas", "Ines", "Jonas"]} onChange={({ value }) => text.set(value)} />
    </View>
  );
}
