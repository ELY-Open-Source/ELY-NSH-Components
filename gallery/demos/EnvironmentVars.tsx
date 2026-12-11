import { View } from "nsh";
import { EnvironmentVars } from "ely/ai";
import { sample } from "../samples/ai";

/** 2618 EnvironmentVars: a workflow's environment variables: the environment to edit, its variables as key and value rows, and a key to save them. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnvironmentVars pairs={sample.env_pairs} environment={0} />
      <EnvironmentVars pairs={sample.env_pairs_prod} environment={2} variant="ink" />
    </View>
  );
}
