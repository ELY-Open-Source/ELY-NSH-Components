import { View } from "nsh";
import { DoctorCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0836 DoctorCard: a doctor to book: their photo, name and specialty, figures like rating and years in practice, whether they take patients now, their patient score as lit steps, and a key to book. */
export function Demo() {
  return (
    <View class="gap-6">
      <DoctorCard name={sample.clinicians[0]} specialty={sample.specialties[0]} src={sample.photos[1]} values={sample.doctor_figures} score={5} />
      <DoctorCard name={sample.clinicians[1]} specialty={sample.specialties[1]} values={sample.doctor_figures} score={4} presence={2} variant="hover" />
    </View>
  );
}
