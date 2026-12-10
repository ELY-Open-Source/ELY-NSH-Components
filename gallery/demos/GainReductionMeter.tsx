import { View } from "nsh";
import { GainReductionMeter } from "ely/audio";

/** 1367 GainReductionMeter: how much gain a dynamics effect takes off: a needle from 0 to -20 dB, the most it took as a figure, and a key to clear that hold. */
export function Demo() {
  return (
    <View class="gap-6">
      <GainReductionMeter value={3} hold={6.5} />
      <GainReductionMeter value={9} hold={12} variant="ink" />
    </View>
  );
}
