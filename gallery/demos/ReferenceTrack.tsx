import { View } from "nsh";
import { ReferenceTrack } from "ely/audio";
import { sample } from "../samples/audio";

/** 1308 ReferenceTrack: a finished song to compare the mix against: the reference picker, A/B keys for the mix and the reference, the reference's waveform, and the loudness gap with a key to match it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReferenceTrack references={sample.reference_songs} peaks={sample.vocal_peaks} duration={214} gap={2.4} />
      <ReferenceTrack references={sample.reference_songs} chosen={1} peaks={sample.vocal_peaks} duration={198} gap={-1.2} variant="ink" />
    </View>
  );
}
