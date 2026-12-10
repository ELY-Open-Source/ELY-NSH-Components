import { View } from "nsh";
import { VitalsFlowsheet } from "ely/medical";
import { sample } from "../samples/medical";

/** 0858 VitalsFlowsheet: a vitals flowsheet: each vital in a row against the charting times in columns, and the row picked drawn as a trend under the sheet. */
export function Demo() {
  return (
    <View class="gap-6">
      <VitalsFlowsheet vitals={sample.vital_rows} units={sample.vital_units} times={sample.chart_times} values={sample.vital_series} />
      <VitalsFlowsheet vitals={sample.vital_rows} units={sample.vital_units} times={sample.chart_times} values={sample.vital_series} variant="striped" />
    </View>
  );
}
