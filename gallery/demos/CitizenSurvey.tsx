import { View } from "nsh";
import { CitizenSurvey } from "ely/gov";
import { sample } from "../samples/gov";

/** 2524 CitizenSurvey: a citizen survey: the questions as steps, one question at a time with its answers, back and next keys, and a send key at the end. */
export function Demo() {
  return (
    <View class="gap-6">
      <CitizenSurvey questions={sample.survey_questions} options={sample.survey_options} />
      <CitizenSurvey questions={sample.survey_questions} options={sample.survey_options} variant="numbered" />
    </View>
  );
}
