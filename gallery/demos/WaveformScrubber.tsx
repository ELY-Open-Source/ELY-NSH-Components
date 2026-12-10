import { View } from "nsh";
import { WaveformScrubber } from "ely/media";
import { sample } from "../samples/media";

/** 2010 WaveformScrubber: seeking by the sound itself: the waveform painted as it plays, a drag moving the playhead, with the time gone and the time left at its ends. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaveformScrubber peaks={sample.wave} at={420} length={2880} />
      <WaveformScrubber peaks={sample.wave} at={1200} length={2880} playing={true} variant="ink" />
    </View>
  );
}
