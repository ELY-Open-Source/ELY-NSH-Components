import { signal, Text, View } from "nsh";
import { FindReplace } from "ely-nsh";

export default function FindReplaceDemo() {
  const notes = signal("Record the kick first. The kick needs a tighter sub, so cut the kick below 40 Hz. Keep the snare dry.");
  return (
    <View class="w-[480px] max-w-full gap-6">
      <FindReplace label="Session notes" text={notes()} onReplace={({ value }) => notes.set(value)} />
      <Text class="text-sm text-muted-foreground">{notes()}</Text>
    </View>
  );
}
