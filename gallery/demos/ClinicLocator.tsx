import { View } from "nsh";
import { ClinicLocator } from "ely/medical";
import { sample } from "../samples/medical";

/** 0851 ClinicLocator: clinics near the patient: each plotted by how far east and north it lies, open now or all of them, and the list with distance and hours. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClinicLocator clinics={sample.clinics} lines={sample.clinic_lines} places={sample.clinic_places} open={[0, 2]} />
      <ClinicLocator clinics={sample.clinics} lines={sample.clinic_lines} places={sample.clinic_places} open={[0, 2]} variant="bubble" />
    </View>
  );
}
