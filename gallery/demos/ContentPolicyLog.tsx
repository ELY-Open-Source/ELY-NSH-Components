import { View } from "nsh";
import { ContentPolicyLog } from "ely/ai";
import { sample } from "../samples/ai";

/** 2628 ContentPolicyLog: what content policies caught: the filters on with the match count, and each event with its time, policy, action and an excerpt. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContentPolicyLog filters={sample.policy_filters} rows={sample.policy_rows} />
      <ContentPolicyLog filters={sample.policy_filters} rows={sample.policy_rows} variant="tray" />
    </View>
  );
}
