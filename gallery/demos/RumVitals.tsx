import { View } from "nsh";
import { RumVitals } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1215 RumVitals: what real users feel: largest paint, input delay and layout shift at the 75th percentile with their change and a good, fair or poor rating, and each page's paint times as a box plot. */
export function Demo() {
  return (
    <View class="gap-6">
      <RumVitals vitals={sample.vitals} previous={sample.vitals_before} pages={sample.pages} samples={sample.paint_samples} />
      <RumVitals vitals={sample.vitals} previous={sample.vitals_before} pages={sample.pages} samples={sample.paint_samples} variant="points" />
    </View>
  );
}
