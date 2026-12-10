import { View } from "nsh";
import { ReviewPlayer } from "ely/video";
import { sample } from "../samples/video";

/** 1463 ReviewPlayer: the review cut playing with captions, and the speed to watch it at. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReviewPlayer src={sample.clip_src} title="Harbour v3" poster={sample.still} cues={sample.cues} times={sample.cue_times} speed={1} />
      <ReviewPlayer src={sample.clip_src} title="Teaser v7" poster={sample.still} cues={sample.cues} times={sample.cue_times} speed={1.5} variant="theater" />
    </View>
  );
}
