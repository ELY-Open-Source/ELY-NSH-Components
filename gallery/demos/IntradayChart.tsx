import { View } from "nsh";
import { IntradayChart } from "ely/finance";
import { sample } from "../samples/finance";

/** 0368 IntradayChart: the day's price against its VWAP, the last price on a readout and the range picked on a segmented switch. */
export function Demo() {
  return (
    <View class="gap-6">
      <IntradayChart prices={[187.0, 187.6, 186.9, 188.2, 188.8, 188.1, 189.34]} vwap={[187.0, 187.2, 187.1, 187.5, 187.9, 188.0, 188.2]} ticks={sample.session_ticks} />
      <IntradayChart prices={[187.0, 187.6, 186.9, 188.2, 188.8, 188.1, 189.34]} vwap={[187.0, 187.2, 187.1, 187.5, 187.9, 188.0, 188.2]} ticks={sample.session_ticks} variant="area" />
    </View>
  );
}
