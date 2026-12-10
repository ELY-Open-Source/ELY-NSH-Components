import { View } from "nsh";
import { QuestionFillBlank } from "ely/education";
import { sample } from "../samples/education";

/** 0973 QuestionFillBlank: a sentence with gaps: the text runs with a field in each gap, a key checks them, and each wrong gap shows its answer under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestionFillBlank progress={sample.q_progress[2]} parts={sample.blank_parts} answers={sample.blank_answers} />
      <QuestionFillBlank progress={sample.q_progress[3]} parts={sample.blank_parts} answers={sample.blank_answers} variant="card" />
    </View>
  );
}
