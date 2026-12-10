import { View } from "nsh";
import { ChurnSurvey } from "ely/media";
import { sample } from "../samples/media";

/** 2049 ChurnSurvey: asking why someone leaves: the reasons to pick from, a line for more, and keys to stay with an offer or to cancel. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChurnSurvey offer={sample.stay_offer} />
      <ChurnSurvey offer={sample.stay_offer} variant="multi" />
    </View>
  );
}
