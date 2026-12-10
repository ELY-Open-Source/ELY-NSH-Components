import { View } from "nsh";
import { FluidBalanceChart } from "ely/medical";
import { sample } from "../samples/medical";

/** 0867 FluidBalanceChart: a patient's fluid balance: intake and output by hour as bars, the totals in and out, and the net balance signed. */
export function Demo() {
  return (
    <View class="gap-6">
      <FluidBalanceChart hours={sample.fluid_hours} intake={sample.fluid_in} output={sample.fluid_out} />
      <FluidBalanceChart hours={sample.fluid_hours} intake={sample.fluid_in} output={sample.fluid_out} variant="stacked" />
    </View>
  );
}
