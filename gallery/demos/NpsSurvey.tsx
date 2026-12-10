import { View } from "nsh";
import { NpsSurvey } from "ely/saas";
import { sample } from "../samples/saas";

/** 1144 NpsSurvey: how likely a user is to recommend the product: a 0 to 10 scale, then a follow-up question that fits the score given, sent or dismissed. */
export function Demo() {
  return (
    <View class="gap-6">
      <NpsSurvey product={sample.product} />
      <NpsSurvey product={sample.product} variant="ink" />
    </View>
  );
}
