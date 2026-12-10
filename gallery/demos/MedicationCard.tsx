import { View } from "nsh";
import { MedicationCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0894 MedicationCard: one medicine: its picture, name and strength, how to take it, the dose, times a day and tablets left on a strip, and keys to take it now or skip. */
export function Demo() {
  return (
    <View class="gap-6">
      <MedicationCard name={sample.meds[0]} strength="500 MG" how={sample.med_how} src={sample.photos[4]} values={sample.med_values} />
      <MedicationCard name={sample.meds[1]} strength="10 MG" how={sample.med_how} values={sample.med_values} variant="ink" />
    </View>
  );
}
