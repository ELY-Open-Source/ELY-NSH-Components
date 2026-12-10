import { View } from "nsh";
import { TranscriptView } from "ely/education";
import { sample } from "../samples/education";

/** 1014 TranscriptView: a student's academic record: the terms as tabs, the courses taken that term with credits and grades, the term and overall grade point average with credits earned, and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TranscriptView terms={sample.terms} courses={sample.transcript} values={sample.transcript_values} />
      <TranscriptView terms={sample.terms} courses={sample.transcript} values={sample.transcript_values} variant="striped" />
    </View>
  );
}
