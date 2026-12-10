import { View } from "nsh";
import { WaveformZoom } from "ely/audio";
import { sample } from "../samples/audio";

/** 1337 WaveformZoom: a waveform to zoom into: the zoom steps, the wave at that zoom with its playhead, and the zoom and position as words. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaveformZoom peaks={sample.vocal_peaks} duration={24} at={6.5} />
      <WaveformZoom peaks={sample.vocal_peaks} duration={24} at={12} variant="ink" />
    </View>
  );
}
