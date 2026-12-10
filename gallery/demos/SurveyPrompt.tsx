import { View } from "nsh";
import { SurveyPrompt } from "ely/medical";
import { sample } from "../samples/medical";

/** 0835 SurveyPrompt: a short satisfaction survey after a visit: a star score, a comment asked for when the score is low, and keys to send or not now. */
export function Demo() {
  return (
    <View class="gap-6">
      <SurveyPrompt visit={sample.visit_line} />
      <SurveyPrompt visit={sample.visit_line} variant="bars" />
    </View>
  );
}
