import { signal, View } from "nsh";
import { SlashMenu } from "ely-nsh";

export default function SlashMenuDemo() {
  const text = signal("");
  return (
    <View class="w-[360px] max-w-full">
      <SlashMenu label="Insert block" value={text()} options={["Heading", "List", "Quote", "Code", "Divider"]} onChange={({ value }) => text.set(value)} />
    </View>
  );
}
