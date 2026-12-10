import { View } from "nsh";
import { PnlCalendar } from "ely/finance";
import { sample } from "../samples/finance";

/** 0402 PnlCalendar: daily P&L on a month grid shaded by gain and loss, the month stepped with the arrows and its total on a readout. */
export function Demo() {
  return (
    <View class="gap-6">
      <PnlCalendar months={sample.pnl_months} days={[[120, -40, 310, 80, -150, 60, 220, -90, 40, 180, -30, 90, 260, -210, 70, 140, 30, -60, 110, 200], [-80, 40, -120, 60, 90, 150, -20, 30, -70, 110, 40, 60, -140, 80, 20, 170, -40, 90, 30, 60]]} totals={sample.pnl_totals} />
      <PnlCalendar months={sample.pnl_months} days={[[120, -40, 310, 80, -150, 60, 220, -90, 40, 180], [-80, 40, -120, 60, 90, 150, -20, 30, -70, 110]]} totals={sample.pnl_totals} value={1} variant="dots" />
    </View>
  );
}
