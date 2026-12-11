import { View } from "nsh";
import { ApprovalRequest } from "ely/ai";
import { sample } from "../samples/ai";

/** 2552 ApprovalRequest: an action waiting on you: what the agent wants to do at what risk, the tool, target and cost, a key to deny and a key held down to approve. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApprovalRequest action={sample.approve_action} detail={sample.approve_detail} risk={1} facts={sample.approve_facts} />
      <ApprovalRequest action={sample.approve_action_2} detail={sample.approve_detail_2} risk={2} facts={sample.approve_facts_2} variant="cells" />
    </View>
  );
}
