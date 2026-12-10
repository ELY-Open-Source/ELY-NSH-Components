import { View } from "nsh";
import { ResampleButton } from "ely/audio";
import { sample } from "../samples/audio";

/** 1345 ResampleButton: printing a track's sound to new audio: the source track, the sample rate, a progress bar while it renders, and the key to start. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResampleButton sources={sample.song_tracks} rates={sample.sample_rates} progress={0} />
      <ResampleButton sources={sample.song_tracks} rates={sample.sample_rates} progress={0.45} loading variant="accent" />
    </View>
  );
}
