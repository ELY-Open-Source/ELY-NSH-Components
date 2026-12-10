import { View } from "nsh";
import { LabOrderForm } from "ely/medical";
import { sample } from "../samples/medical";

/** 0874 LabOrderForm: ordering lab tests: the tests ticked with the tube each needs, how urgent, the clinical question for the lab, and a key to send the order once a test is ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <LabOrderForm tests={sample.lab_panels} tubes={sample.tubes} />
      <LabOrderForm tests={sample.lab_panels} tubes={sample.tubes} variant="card" />
    </View>
  );
}
