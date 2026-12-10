import { View } from "nsh";
import { PatientBanner } from "ely/medical";
import { sample } from "../samples/medical";

/** 0855 PatientBanner: the strip that names the patient on every clinical screen: photo, name, age, sex, birth date and record number, each allergy as a lamp-red tag, and flags like code status. */
export function Demo() {
  return (
    <View class="gap-6">
      <PatientBanner name={sample.patient} src={sample.photos[0]} facts={sample.patient_facts} allergies={sample.allergens.slice(0, 2)} flags={sample.flags} />
      <PatientBanner name={sample.patient} facts={sample.patient_facts} allergies={[]} flags={[]} variant="ink" />
    </View>
  );
}
