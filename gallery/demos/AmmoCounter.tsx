import { View } from "nsh";
import { AmmoCounter } from "ely/game";

/** 2074 AmmoCounter: rounds in the magazine on a segment readout, the rounds held in reserve, the magazine as LEDs, and a reload key. */
export function Demo() {
  return (
    <View class="gap-6">
      <AmmoCounter loaded={24} capacity={30} reserve={120} />
      <AmmoCounter loaded={3} capacity={8} reserve={16} variant="lcd" />
    </View>
  );
}
