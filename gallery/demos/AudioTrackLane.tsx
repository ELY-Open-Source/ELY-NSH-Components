import { View } from "nsh";
import { AudioTrackLane } from "ely/video";
import { sample } from "../samples/video";

/** 1389 AudioTrackLane: one sound track under the picture: its name, mute and clip lamp, the wave with the playhead, and a meter. */
export function Demo() {
  return (
    <View class="gap-6">
      <AudioTrackLane name="A1" peaks={sample.dialog_peaks} at={6} duration={24} level={-14} />
      <AudioTrackLane name="A2" peaks={sample.dialog_peaks} at={18} duration={24} level={-0.5} variant="ink" />
    </View>
  );
}
