import { View } from "nsh";
import { ScratchpadView } from "ely/ai";
import { sample } from "../samples/ai";

/** 2559 ScratchpadView: the agent's scratchpad: its working notes in Markdown to read or edit, with when they last changed. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScratchpadView value={sample.scratch_notes} updated={sample.scratch_updated} />
      <ScratchpadView value={sample.scratch_notes} updated={sample.scratch_updated} variant="tabs" />
    </View>
  );
}
