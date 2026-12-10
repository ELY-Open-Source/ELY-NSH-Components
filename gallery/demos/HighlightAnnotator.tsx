import { View } from "nsh";
import { HighlightAnnotator } from "ely/education";
import { sample } from "../samples/education";

/** 0940 HighlightAnnotator: marking up a passage: the words being studied lit in the passage, a field to change them, a pen colour for the marks, and the notes left on the passage as a thread. */
export function Demo() {
  return (
    <View class="gap-6">
      <HighlightAnnotator passage={sample.passage} marked={sample.marked} authors={sample.note_authors} notes={sample.annotations} times={sample.note_times} />
      <HighlightAnnotator passage={sample.passage} marked={sample.marked} authors={sample.note_authors} notes={sample.annotations} times={sample.note_times} variant="underline" />
    </View>
  );
}
