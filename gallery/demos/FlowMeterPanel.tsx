import { View } from "nsh";
import { FlowMeterPanel } from "ely/energy";
import { sample } from "../samples/energy";

/** 2401 FlowMeterPanel: a flow meter on its panel: the flow rate, the totalizer in a backlit window, a lamp while it is in calibration, and a power key. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlowMeterPanel serial={4471} rate="1284.6" totals={sample.totalizer} />
      <FlowMeterPanel serial={5120} rate="0.0" totals={sample.totalizer} lit={true} variant="ink" />
    </View>
  );
}
