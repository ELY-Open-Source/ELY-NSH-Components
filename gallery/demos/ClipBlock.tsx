import { View } from "nsh";
import { ClipBlock } from "ely/audio";
import { sample } from "../samples/audio";

/** 1276 ClipBlock: a clip on the timeline: its name and bars, a sketch of its level, and keys to duplicate, split or delete it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClipBlock name={sample.clip_names[0]} start={5} length={4} levels={sample.clip_levels} />
      <ClipBlock name={sample.clip_names[1]} start={9} length={8} levels={sample.clip_levels} variant="ink" />
    </View>
  );
}
