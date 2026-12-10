import { View } from "nsh";
import { ChargeStatus } from "ely/car";
import { sample } from "../samples/car";

/** 1691 ChargeStatus: the car charging now: the battery, the rate, the range added and the time to the limit in a strip, and a key to stop. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargeStatus charge={0.54} charging figures={sample.charge_figures} />
      <ChargeStatus charge={0.8} figures={sample.charge_figures} variant="bar" />
    </View>
  );
}
