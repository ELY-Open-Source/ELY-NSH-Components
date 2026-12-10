import { View } from "nsh";
import { BitcrusherPanel } from "ely/audio";

/** 1360 BitcrusherPanel: a bitcrusher: the bit depth and the sample rate it drops to on step sliders, both as a figure, and the mix. */
export function Demo() {
  return (
    <View class="gap-6">
      <BitcrusherPanel bits={8} rate={12} mix={0.5} />
      <BitcrusherPanel bits={4} rate={6} mix={0.8} variant="lcd" />
    </View>
  );
}
