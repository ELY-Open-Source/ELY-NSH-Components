import { View } from "nsh";
import { DoctorSearch } from "ely/medical";
import { sample } from "../samples/medical";

/** 0837 DoctorSearch: finding a doctor: a search by name, specialty or clinic with recent searches, specialties as chips to narrow by, and the doctors that match with their line. */
export function Demo() {
  return (
    <View class="gap-6">
      <DoctorSearch doctors={sample.clinicians} details={sample.clinician_lines} specialties={sample.specialties} recent={sample.recent_searches} />
      <DoctorSearch doctors={sample.clinicians} details={sample.clinician_lines} specialties={sample.specialties} recent={[]} variant="inset" />
    </View>
  );
}
