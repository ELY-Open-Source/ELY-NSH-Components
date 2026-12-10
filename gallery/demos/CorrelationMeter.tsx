import { View } from "nsh";
import { CorrelationMeter } from "ely/audio";

/** 1302 CorrelationMeter: how the left and right channels agree: the scope of the stereo image, a needle from out of phase to mono, and a warning while out of phase. */
export function Demo() {
  return (
    <View class="gap-6">
      <CorrelationMeter value={0.62} level={0.7} />
      <CorrelationMeter value={-0.3} level={0.5} variant="outline" />
    </View>
  );
}
