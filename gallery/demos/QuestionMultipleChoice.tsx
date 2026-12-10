import { View } from "nsh";
import { QuestionMultipleChoice } from "ely/education";
import { sample } from "../samples/education";

/** 0971 QuestionMultipleChoice: a question with one right answer: where it sits in the test, the question, the choices, a key that checks the pick, and whether it was right with the reason. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestionMultipleChoice progress={sample.q_progress[0]} question={sample.mc_question} options={sample.mc_options} answer={2} reason={sample.mc_reason} />
      <QuestionMultipleChoice progress={sample.q_progress[1]} question={sample.mc_question} options={sample.mc_options} answer={2} reason={sample.mc_reason} variant="card" />
    </View>
  );
}
