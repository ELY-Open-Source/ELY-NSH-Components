import { View } from "nsh";
import { WaveformScope } from "ely/video";
import { sample } from "../samples/video";

/** 1411 WaveformScope: the waveform scope: the frame's levels as a trace, the view to show, and the brightest level in IRE. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaveformScope samples={sample.luma_trace} peak={96} />
      <WaveformScope samples={sample.luma_trace} peak={104} variant="outline" />
    </View>
  );
}
