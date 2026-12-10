import { View } from "nsh";
import { TrackLane } from "ely/audio";
import { sample } from "../samples/audio";

/** 1275 TrackLane: one track's lane: its name, the audio drawn as a waveform with a playhead, and the clip's time readout. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrackLane name={sample.song_tracks[2]} peaks={sample.vocal_peaks} duration={24} at={6} />
      <TrackLane name={sample.song_tracks[2]} peaks={sample.vocal_peaks} duration={24} variant="ink" />
    </View>
  );
}
