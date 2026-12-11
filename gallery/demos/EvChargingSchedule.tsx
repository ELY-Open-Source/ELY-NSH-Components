import { View } from "nsh";
import { EvChargingSchedule } from "ely/energy";
import { sample } from "../samples/energy";

/** 2382 EvChargingSchedule: charging the car: the time it must be ready, the charge to reach, a switch for charging when power is cheap, and the power planned each hour. */
export function Demo() {
  return (
    <View class="gap-6">
      <EvChargingSchedule ready="07:00" target={80} checked={true} hours={sample.night_hours} plan={[0, 0, 7.4, 7.4, 7.4, 3.2, 0]} />
      <EvChargingSchedule ready="06:30" target={100} hours={sample.night_hours} plan={[7.4, 7.4, 7.4, 7.4, 7.4, 7.4, 2.1]} variant="period" />
    </View>
  );
}
