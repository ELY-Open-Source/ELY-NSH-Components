import { View } from "nsh";
import { ActiveSpeakerHighlight } from "ely/social";
import { sample } from "../samples/social";

/** 1928 ActiveSpeakerHighlight: the tile of whoever speaks: a frame tagged speaking that closes round their avatar, their name, and their voice level on a lamp bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <ActiveSpeakerHighlight name={sample.people[2]} src={sample.avatar} level={0.7} live={true} />
      <ActiveSpeakerHighlight name={sample.people[3]} level={0.7} live={false} variant="ruler" />
    </View>
  );
}
