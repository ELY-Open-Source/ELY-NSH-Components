import { View } from "nsh";
import { ScadaSummary } from "ely/energy";
import { sample } from "../samples/energy";

/** 2336 ScadaSummary: the SCADA overview: fleet totals, a view per technology with its count, and each site with output, availability and alarms, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScadaSummary totals={sample.scada_totals} counts={sample.scada_counts} rows={sample.scada_rows} />
      <ScadaSummary totals={sample.scada_totals} counts={sample.scada_counts} view={1} rows={sample.scada_rows} variant="open" />
    </View>
  );
}
