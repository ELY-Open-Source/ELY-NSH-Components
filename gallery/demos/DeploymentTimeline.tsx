import { View } from "nsh";
import { DeploymentTimeline } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1187 DeploymentTimeline: what went where and when: a switch between environments, that environment's deploys on a rail with the live one tagged, and the chosen deploy's version, author and duration. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeploymentTimeline environments={sample.environments} versions={sample.deploy_versions} targets={sample.deploy_targets} times={sample.deploy_times} authors={sample.deploy_authors} minutes={sample.deploy_minutes} />
      <DeploymentTimeline environments={sample.environments} versions={sample.deploy_versions} targets={sample.deploy_targets} times={sample.deploy_times} authors={sample.deploy_authors} minutes={sample.deploy_minutes} variant="ledger" />
    </View>
  );
}
