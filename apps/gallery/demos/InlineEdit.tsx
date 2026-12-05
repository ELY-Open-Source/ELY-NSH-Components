import { signal, View } from "nsh";
import { InlineEdit } from "ely-nsh";

export default function InlineEdits() {
  const title = signal("Night Drive");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <InlineEdit label="Track title" variant="title" size="large" placeholder="Untitled" value={title()} onChange={({ value }) => title.set(value)} />
      <InlineEdit label="Track title" placeholder="Untitled" value={title()} onChange={({ value }) => title.set(value)} />
    </View>
  );
}
