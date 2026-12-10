import { View } from "nsh";
import { SlateClapper } from "ely/video";
import { sample } from "../samples/video";

/** 1461 SlateClapper: the slate: production, roll, scene and take in cells, the timecode, and a key to clap that moves on to the next take. */
export function Demo() {
  return (
    <View class="gap-6">
      <SlateClapper facts={sample.slate_facts} take={3} frames={123456} />
      <SlateClapper facts={sample.slate_facts} take={1} frames={4520} variant="lcd" />
    </View>
  );
}
