import { View } from "nsh";
import { ImmunizationRecord } from "ely/medical";
import { sample } from "../samples/medical";

/** 0823 ImmunizationRecord: the vaccines a person has had on a rail with dates and doses, a code that carries the record for a check-in desk, and a key to share it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ImmunizationRecord vaccines={sample.vaccines} dates={sample.vaccine_dates} doses={sample.vaccine_doses} code="IMM-NO-48210" />
      <ImmunizationRecord vaccines={sample.vaccines} dates={sample.vaccine_dates} doses={sample.vaccine_doses} code="IMM-NO-48210" variant="ledger" />
    </View>
  );
}
