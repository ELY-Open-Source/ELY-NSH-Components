import { View } from "nsh";
import { EconomicCalendar } from "ely/finance";
import { sample } from "../samples/finance";

/** 0433 EconomicCalendar: the week's macro releases placed by day and hour, impact levels filtered on chips. */
export function Demo() {
  return (
    <View class="gap-6">
      <EconomicCalendar start={sample.week_start} releases={sample.releases} />
      <EconomicCalendar start={sample.week_start} releases={sample.releases} variant="day" />
    </View>
  );
}
