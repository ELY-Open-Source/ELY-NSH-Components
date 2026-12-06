import { signal, View } from "nsh";
import { MarkdownEditor } from "ely-nsh";

export default function MarkdownEditorDemo() {
  const notes = signal("# Night drive\nThe **kick** sits tight, so check `gain` on the bass.");
  return (
    <View class="w-full max-w-[720px] h-[320px]">
      <MarkdownEditor label="Mix notes" value={notes()} onChange={({ value }) => notes.set(value)} />
    </View>
  );
}
