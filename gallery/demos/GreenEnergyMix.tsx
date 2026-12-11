import { View } from "nsh";
import { GreenEnergyMix } from "ely/energy";
import { sample } from "../samples/energy";

/** 2392 GreenEnergyMix: where the power comes from: the renewable share on a bar of lamps, and each source's share as tiles. */
export function Demo() {
  return (
    <View class="gap-6">
      <GreenEnergyMix renewable={0.58} sources={sample.mix_sources} shares={[34, 18, 9, 22, 12, 5]} />
      <GreenEnergyMix renewable={0.31} sources={sample.mix_sources} shares={[14, 9, 8, 41, 22, 6]} variant="outline" />
    </View>
  );
}
