import { View } from "nsh";
import { TrunkFrunk } from "ely/car";

/** 1680 TrunkFrunk: the front and rear boots: a lamp for each that lights while open, and a key held to open each. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrunkFrunk open={[1]} />
      <TrunkFrunk open={[]} variant="signal" />
    </View>
  );
}
