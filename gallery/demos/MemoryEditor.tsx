import { View } from "nsh";
import { MemoryEditor } from "ely/ai";
import { sample } from "../samples/ai";

/** 2575 MemoryEditor: editing one memory: its title, whether it is about you or the project, the memory itself, its tags, and keys to save or forget it. */
export function Demo() {
  return (
    <View class="gap-6">
      <MemoryEditor title={sample.mem_title} text={sample.mem_text} tags={sample.mem_tags} />
      <MemoryEditor title={sample.mem_title} text={sample.mem_text} tags={sample.mem_tags} scope={1} variant="bare" />
    </View>
  );
}
