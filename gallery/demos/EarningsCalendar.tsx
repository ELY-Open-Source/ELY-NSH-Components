import { View } from "nsh";
import { EarningsCalendar } from "ely/finance";
import { sample } from "../samples/finance";

/** 0420 EarningsCalendar: upcoming earnings on an agenda by day, before or after the bell on each, a chip keeping only the watchlist's. */
export function Demo() {
  return (
    <View class="gap-6">
      <EarningsCalendar reports={sample.earnings} watched={[0, 2]} />
      <EarningsCalendar reports={sample.earnings} watched={[1]} variant="compact" />
    </View>
  );
}
