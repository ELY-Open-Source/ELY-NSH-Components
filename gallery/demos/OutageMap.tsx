import { View } from "nsh";
import { OutageMap } from "ely/energy";
import { sample } from "../samples/energy";

/** 2306 OutageMap: where the lights are out: totals in a strip, and customers out by area and hour in a grid of cells to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutageMap totals={sample.outage_totals} areas={sample.areas} hours={sample.hours} out={sample.customers_out} />
      <OutageMap totals={sample.outage_totals} areas={sample.areas} hours={sample.hours} out={sample.customers_out} variant="dots" />
    </View>
  );
}
