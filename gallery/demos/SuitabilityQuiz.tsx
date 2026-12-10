import { View } from "nsh";
import { SuitabilityQuiz } from "ely/finance";
import { sample } from "../samples/finance";

/** 0445 SuitabilityQuiz: the suitability questionnaire one question at a time, progress along a cell bar, back and next stepping through. */
export function Demo() {
  return (
    <View class="gap-6">
      <SuitabilityQuiz questions={sample.quiz_questions} options={sample.quiz_options} />
      <SuitabilityQuiz questions={sample.quiz_questions} options={sample.quiz_scales} variant="scale" />
    </View>
  );
}
