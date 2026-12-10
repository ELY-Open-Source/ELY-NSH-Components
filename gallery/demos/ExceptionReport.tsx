import { View } from "nsh";
import { ExceptionReport } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0801 ExceptionReport: a period's shipment exceptions: their causes as a funnel from most to least, the active filters as removable tags, and each exception in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExceptionReport causes={sample.causes} counts={[142, 88, 41, 17]} filters={sample.exception_filters} rows={sample.exception_rows} />
      <ExceptionReport causes={sample.causes} counts={[142, 88, 41, 17]} filters={[]} rows={sample.exception_rows} variant="steps" />
    </View>
  );
}
