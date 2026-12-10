import { View } from "nsh";
import { PreVisitQuestionnaire } from "ely/medical";
import { sample } from "../samples/medical";

/** 0846 PreVisitQuestionnaire: questions to answer before a visit, one at a time with how far along, the answers kept as they go, and back, next and send keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <PreVisitQuestionnaire questions={sample.questions} options={sample.question_options} />
      <PreVisitQuestionnaire questions={sample.questions} options={sample.question_options} variant="multi" />
    </View>
  );
}
