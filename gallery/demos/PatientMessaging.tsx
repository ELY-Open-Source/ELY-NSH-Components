import { View } from "nsh";
import { PatientMessaging } from "ely/medical";
import { sample } from "../samples/medical";

/** 0834 PatientMessaging: messages with a care team: who is answering and whether they are in, the usual reply time, the thread, and a field to write and send. */
export function Demo() {
  return (
    <View class="gap-6">
      <PatientMessaging team={sample.clinicians[0]} authors={sample.message_authors} messages={sample.messages} times={sample.message_times} me={sample.patient_first} />
      <PatientMessaging team={sample.clinicians[0]} status={1} authors={sample.message_authors} messages={sample.messages} times={sample.message_times} me={sample.patient_first} variant="log" />
    </View>
  );
}
