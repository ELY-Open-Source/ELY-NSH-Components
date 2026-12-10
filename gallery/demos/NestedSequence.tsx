import { View } from "nsh";
import { NestedSequence } from "ely/video";
import { sample } from "../samples/video";

/** 1405 NestedSequence: a sequence inside another: the trail of sequences above it, its clips as a list, and a key to flatten it into its parent. */
export function Demo() {
  return (
    <View class="gap-6">
      <NestedSequence path={sample.sequence_path} clips={sample.edit_clips} lengths={sample.clip_lengths_shown} />
      <NestedSequence path={sample.sequence_path} clips={sample.edit_clips} lengths={sample.clip_lengths_shown} variant="index" />
    </View>
  );
}
