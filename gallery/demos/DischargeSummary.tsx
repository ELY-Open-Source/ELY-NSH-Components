import { View } from "nsh";
import { DischargeSummary } from "ely/medical";
import { sample } from "../samples/medical";

/** 0871 DischargeSummary: going home from hospital: the stay set out as terms, the medicines to take at home, the instructions ticked as understood, and a key to print once all are ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <DischargeSummary details={sample.stay_details} medicines={sample.home_meds} doses={sample.home_doses} instructions={sample.instructions} />
      <DischargeSummary details={sample.stay_details} medicines={sample.home_meds} doses={sample.home_doses} instructions={sample.instructions} variant="cells" />
    </View>
  );
}
