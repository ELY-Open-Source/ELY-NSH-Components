import { View } from "nsh";
import { DriverEarnings } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0792 DriverEarnings: what a driver has earned: today's total with its trend, each day of the week as bars, the split into base, tips and bonus, and a key to cash out. */
export function Demo() {
  return (
    <View class="gap-6">
      <DriverEarnings today={sample.earnings_today} week={[1180, 1320, 990, 1240, 0, 0, 0]} split={sample.earnings_split} trend={sample.earnings_trend} currency="NOK" />
      <DriverEarnings today={sample.earnings_today} week={[1180, 1320, 990, 1240, 0, 0, 0]} split={sample.earnings_split} trend={sample.earnings_trend} currency="NOK" variant="ink" />
    </View>
  );
}
