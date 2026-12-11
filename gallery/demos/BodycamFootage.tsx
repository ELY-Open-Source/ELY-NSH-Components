import { View } from "nsh";
import { BodycamFootage } from "ely/gov";
import { sample } from "../samples/gov";

/** 2502 BodycamFootage: body camera footage: the clips with officer and time, the chosen clip in a player, and a key to mark it as evidence. */
export function Demo() {
  return (
    <View class="gap-6">
      <BodycamFootage clips={sample.clips} lines={sample.clip_lines} sources={sample.clip_sources} />
      <BodycamFootage clips={sample.clips} lines={sample.clip_lines} sources={sample.clip_sources} variant="theater" />
    </View>
  );
}
