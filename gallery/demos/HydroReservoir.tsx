import { View } from "nsh";
import { HydroReservoir } from "ely/energy";
import { sample } from "../samples/energy";

/** 2334 HydroReservoir: a reservoir: the level between its floor and crest on a bar of lamps, inflow, outflow and head, and the level over the coming days. */
export function Demo() {
  return (
    <View class="gap-6">
      <HydroReservoir level={0.64} flows={sample.reservoir_flows} days={sample.weekdays} forecast={[612.4, 612.9, 613.3, 613.6, 613.8, 614.1, 614.2]} />
      <HydroReservoir level={0.21} flows={sample.reservoir_flows} days={sample.weekdays} forecast={[598.2, 597.9, 597.5, 597.0, 596.8, 596.5, 596.1]} variant="dot" />
    </View>
  );
}
