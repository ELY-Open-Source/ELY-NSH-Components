import { View } from "nsh";
import { SoapNoteEditor } from "ely/medical";
import { sample } from "../samples/medical";

/** 0859 SoapNoteEditor: writing a SOAP note: subjective, objective, assessment and plan as sections, each with its own page kept while moving between them, and a key to sign the note. */
export function Demo() {
  return (
    <View class="gap-6">
      <SoapNoteEditor patient={sample.patient} />
      <SoapNoteEditor patient={sample.patient} variant="floating" />
    </View>
  );
}
