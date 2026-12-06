import { signal, View } from "nsh";
import { RichTextEditor } from "ely-nsh";

export default function RichTextEditorDemo() {
  const notes = signal("## Session notes\n- Kick take 3 is the keeper\n- Bass needs a second pass");
  return (
    <View class="w-[480px] h-[320px]">
      <RichTextEditor label="Session notes" value={notes()} onChange={({ value }) => notes.set(value)} />
    </View>
  );
}
