import { View } from "nsh";
import { QuestionOrdering } from "ely/education";
import { sample } from "../samples/education";

/** 0975 QuestionOrdering: putting steps in order: the steps in their current order, each with keys to move it up or down, a key that checks the order, and the count in the right place. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestionOrdering progress={sample.q_progress[4]} question={sample.order_question} steps={sample.order_steps} />
      <QuestionOrdering progress={sample.q_progress[5]} question={sample.order_question} steps={sample.order_steps} variant="quiet" />
    </View>
  );
}
