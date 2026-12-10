import { View } from "nsh";
import { QuestionMultiSelect } from "ely/education";
import { sample } from "../samples/education";

/** 0972 QuestionMultiSelect: a question with several right answers: the question with a select-all-that-apply note, the choices to tick, a key that checks them, and how many were right. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestionMultiSelect progress={sample.q_progress[1]} question={sample.ms_question} options={sample.ms_options} answers={[0, 2, 3]} />
      <QuestionMultiSelect progress={sample.q_progress[2]} question={sample.ms_question} options={sample.ms_options} answers={[0, 2, 3]} variant="card" />
    </View>
  );
}
