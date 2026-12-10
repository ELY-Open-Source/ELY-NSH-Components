import { View } from "nsh";
import { BatteryHealth } from "ely/car";
import { sample } from "../samples/car";

/** 1701 BatteryHealth: the battery's health: what is left of its first capacity on a dial, how it has faded, and its cycles and last check. */
export function Demo() {
  return (
    <View class="gap-6">
      <BatteryHealth health={94} trend={sample.health_trend} details={sample.health_details} />
      <BatteryHealth health={88} trend={sample.health_trend} details={sample.health_details} variant="meter" />
    </View>
  );
}
