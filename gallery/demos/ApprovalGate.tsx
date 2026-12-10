import { View } from "nsh";
import { ApprovalGate } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1189 ApprovalGate: a deploy waiting for sign-off: what goes where and who asked, the approvers, a ring of approvals against those required, a comment, and keys to approve or reject. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApprovalGate facts={sample.gate_facts} approvers={sample.approvers} approvals={1} required={2} />
      <ApprovalGate facts={sample.gate_facts} approvers={sample.approvers} approvals={2} required={2} variant="ink" />
    </View>
  );
}
