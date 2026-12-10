import { View } from "nsh";
import { PatientHomeHeader } from "ely/medical";
import { sample } from "../samples/medical";

/** 0817 PatientHomeHeader: the top of a patient's home screen: a greeting by name, the next visit under it, their photo, unread messages on a lamp, and keys for messages and settings. */
export function Demo() {
  return (
    <View class="gap-6">
      <PatientHomeHeader name={sample.patient_first} src={sample.photos[0]} next={sample.next_visit} unread={2} />
      <PatientHomeHeader name={sample.patient_first} next={sample.next_visit} unread={0} variant="ink" />
    </View>
  );
}
