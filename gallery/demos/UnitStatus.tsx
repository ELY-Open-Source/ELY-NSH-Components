import { View } from "nsh";
import { UnitStatus } from "ely/gov";
import { sample } from "../samples/gov";

/** 2492 UnitStatus: setting a unit's status: units with their status, the status keys for the chosen unit, and how many units are in each status. */
export function Demo() {
  return (
    <View class="gap-6">
      <UnitStatus units={sample.units} states={[0, 1, 2, 0, 3]} />
      <UnitStatus units={sample.units} states={[0, 1, 2, 0, 3]} variant="solid" />
    </View>
  );
}
