import { View } from "nsh";
import { SpinWheel } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0672 SpinWheel: a prize wheel drawn as slices of the prizes, spun with a key while spins remain, the prize it lands on shown after. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpinWheel prizes={sample.prizes} result={2} spins={3} />
      <SpinWheel prizes={sample.prizes} result={4} spins={1} variant="donut" />
    </View>
  );
}
