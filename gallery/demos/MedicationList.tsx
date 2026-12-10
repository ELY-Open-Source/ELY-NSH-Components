import { View } from "nsh";
import { MedicationList } from "ely/medical";
import { sample } from "../samples/medical";

/** 0893 MedicationList: a patient's medicines, current or past with the count of each, each row swiped to pin, ask for a refill or stop it. */
export function Demo() {
  return (
    <View class="gap-6">
      <MedicationList names={sample.meds} doses={sample.med_doses} past={[4]} />
      <MedicationList names={sample.meds} doses={sample.med_doses} past={[4]} variant="plates" />
    </View>
  );
}
