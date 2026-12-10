import { View } from "nsh";
import { LatencyIndicator } from "ely/audio";
import { sample } from "../samples/audio";

/** 1333 LatencyIndicator: the delay through the audio system: input, output and round-trip times, the buffer size to choose, and a warning when the round trip is long. */
export function Demo() {
  return (
    <View class="gap-6">
      <LatencyIndicator input={2.9} output={3.4} buffers={sample.buffer_sizes} />
      <LatencyIndicator input={11.6} output={13} buffers={sample.buffer_sizes} buffer={3} variant="ink" />
    </View>
  );
}
