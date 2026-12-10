import { View } from "nsh";
import { ChargeSchedule } from "ely/car";
import { sample } from "../samples/car";

/** 1693 ChargeSchedule: scheduled charging: a switch, the time to start and the time to be ready, and the days it runs. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargeSchedule checked start="23:30" ready="07:00" days={sample.charge_days} />
      <ChargeSchedule start="01:00" ready="06:30" days={[]} variant="period" />
    </View>
  );
}
