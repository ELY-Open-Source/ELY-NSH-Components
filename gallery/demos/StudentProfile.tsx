import { View } from "nsh";
import { StudentProfile } from "ely/education";
import { sample } from "../samples/education";

/** 0997 StudentProfile: one student in full: their card with streak, average and attendance, marks over the term as a sparkline, their record details, their support needs as tags, and a key to message them. */
export function Demo() {
  return (
    <View class="gap-6">
      <StudentProfile name={sample.spot_name} bio={sample.profile_bio} src={sample.photos[0]} values={sample.profile_values} marks={sample.profile_marks} details={sample.profile_details} needs={sample.profile_needs} />
      <StudentProfile name={sample.spot_name} bio={sample.profile_bio} src="" values={sample.profile_values} marks={sample.profile_marks} details={sample.profile_details} needs={[]} variant="hover" />
    </View>
  );
}
