import { View } from "nsh";
import { SignatureTrack } from "ely/audio";
import { sample } from "../samples/audio";

/** 1281 SignatureTrack: the time signatures through the song: a metronome set to the signature now, and a table of where each signature starts. */
export function Demo() {
  return (
    <View class="gap-6">
      <SignatureTrack meters={sample.meters} bars={sample.meter_bars} changes={sample.meter_changes} tempo={110} />
      <SignatureTrack meters={sample.meters} bars={sample.meter_bars} changes={sample.meter_changes} tempo={110} variant="ink" />
    </View>
  );
}
