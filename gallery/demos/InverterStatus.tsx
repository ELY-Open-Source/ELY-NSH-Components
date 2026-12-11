import { View } from "nsh";
import { InverterStatus } from "ely/energy";
import { sample } from "../samples/energy";

/** 2319 InverterStatus: one inverter: its state lamp, AC output, DC and AC readings, and a power key to run or stop it. */
export function Demo() {
  return (
    <View class="gap-6">
      <InverterStatus name="INV-07" state={0} power={1842.6} readings={sample.inverter_readings} running={true} />
      <InverterStatus name="INV-12" state={3} power={0} readings={sample.inverter_readings} variant="delta" />
    </View>
  );
}
