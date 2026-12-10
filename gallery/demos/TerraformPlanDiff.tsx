import { View } from "nsh";
import { TerraformPlanDiff } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1252 TerraformPlanDiff: a Terraform plan before apply: counts to add, change and destroy, a warning when anything is destroyed, the changed resources, the chosen one's diff, and a key held to apply. */
export function Demo() {
  return (
    <View class="gap-6">
      <TerraformPlanDiff resources={sample.tf_resources} before={sample.tf_before} after={sample.tf_after} />
      <TerraformPlanDiff resources={sample.tf_resources} before={sample.tf_before} after={sample.tf_after} variant="unified" />
    </View>
  );
}
