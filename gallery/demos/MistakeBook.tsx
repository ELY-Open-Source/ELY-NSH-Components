import { View } from "nsh";
import { MistakeBook } from "ely/education";
import { sample } from "../samples/education";

/** 0986 MistakeBook: the questions a learner got wrong, kept to revisit: subject chips that filter them, the list, and for the one chosen its right answer with keys to try it again or mark it learned. */
export function Demo() {
  return (
    <View class="gap-6">
      <MistakeBook questions={sample.mistakes} subjects={sample.mistake_subjects} answers={sample.mistake_answers} />
      <MistakeBook questions={sample.mistakes} subjects={sample.mistake_subjects} answers={sample.mistake_answers} variant="index" />
    </View>
  );
}
