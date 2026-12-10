import { View } from "nsh";
import { DoctorRating } from "ely/medical";
import { sample } from "../samples/medical";

/** 0852 DoctorRating: rating a doctor after a visit: the doctor named with their face, a score, what went well picked as chips, a review written, and a key to post it once scored. */
export function Demo() {
  return (
    <View class="gap-6">
      <DoctorRating doctor={sample.clinicians[0]} src={sample.photos[1]} />
      <DoctorRating doctor={sample.clinicians[1]} variant="accent" />
    </View>
  );
}
