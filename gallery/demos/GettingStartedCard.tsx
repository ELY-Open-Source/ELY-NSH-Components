import { View } from "nsh";
import { GettingStartedCard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1072 GettingStartedCard: a card of first steps on a dashboard: the steps with what each does, the finished ones checked, and a key to put the card away. */
export function Demo() {
  return (
    <View class="gap-6">
      <GettingStartedCard steps={sample.start_steps} descriptions={sample.start_details} current={2} />
      <GettingStartedCard steps={sample.start_steps} descriptions={sample.start_details} current={1} variant="row" />
    </View>
  );
}
