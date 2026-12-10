import { View } from "nsh";
import { QuizBuzzer } from "ely/education";
import { sample } from "../samples/education";

/** 0954 QuizBuzzer: first to answer: the question, one big buzzer key, the place the learner buzzed in on a digit window, and who buzzed in and when, in order. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuizBuzzer question={sample.buzz_question} names={sample.buzz_names} times={sample.buzz_times} />
      <QuizBuzzer question={sample.buzz_question} names={sample.buzz_names} times={sample.buzz_times} variant="lcd" />
    </View>
  );
}
