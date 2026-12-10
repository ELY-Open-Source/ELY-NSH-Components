import { View } from "nsh";
import { BatteryList } from "ely/home";
import { sample } from "../samples/home";

/** 1603 BatteryList: every battery device, each with its charge, the lowest first. */
export function Demo() {
  return (
    <View class="gap-6">
      <BatteryList names={sample.battery_names} levels={sample.battery_levels} />
      <BatteryList names={sample.battery_names} levels={sample.battery_levels} variant="bar" />
    </View>
  );
}
