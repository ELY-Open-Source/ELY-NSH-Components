import { View } from "nsh";
import { MemoryViewer } from "ely/ai";
import { sample } from "../samples/ai";

/** 2574 MemoryViewer: what the agent remembers: a search, a switch between all, your and project memories, and each memory with when it was saved. */
export function Demo() {
  return (
    <View class="gap-6">
      <MemoryViewer memories={sample.memories} scopes={[0, 0, 1, 1, 0]} dates={sample.memory_dates} />
      <MemoryViewer memories={sample.memories} scopes={[0, 0, 1, 1, 0]} dates={sample.memory_dates} variant="index" />
    </View>
  );
}
