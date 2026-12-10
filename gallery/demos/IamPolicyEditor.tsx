import { View } from "nsh";
import { IamPolicyEditor } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1249 IamPolicyEditor: writing an access policy: allow or deny, the resource it covers, the actions moved between two lists, the policy as JSON as it is built, and a save key. */
export function Demo() {
  return (
    <View class="gap-6">
      <IamPolicyEditor actions={sample.iam_actions} granted={sample.iam_granted} resource={sample.iam_resource} />
      <IamPolicyEditor actions={sample.iam_actions} granted={sample.iam_granted} resource={sample.iam_resource} variant="bare" />
    </View>
  );
}
