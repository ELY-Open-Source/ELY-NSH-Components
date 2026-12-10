import { View } from "nsh";
import { TriageForm } from "ely/medical";

/** 0870 TriageForm: triage at the front door: the chief complaint, pulse, blood pressure and temperature, the acuity level picked from one to five, and a key to send the patient on. */
export function Demo() {
  return (
    <View class="gap-6">
      <TriageForm />
      <TriageForm variant="list" />
    </View>
  );
}
