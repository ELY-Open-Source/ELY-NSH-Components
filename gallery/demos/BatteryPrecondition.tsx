import { View } from "nsh";
import { BatteryPrecondition } from "ely/car";
import { sample } from "../samples/car";

/** 1702 BatteryPrecondition: warming the battery before a fast charge: a power key, the battery temperature, how warm it is against ready, and when it will be. */
export function Demo() {
  return (
    <View class="gap-6">
      <BatteryPrecondition checked celsius={18} ready={40} until={sample.precondition_until} />
      <BatteryPrecondition celsius={6} ready={0} until={0} variant="segments" />
    </View>
  );
}
