import { View } from "nsh";
import { VersionDeploy } from "ely/ai";
import { sample } from "../samples/ai";

/** 2614 VersionDeploy: shipping a workflow version: the version to ship with its notes, where it has got from draft to production, and keys held down to deploy or press to roll back. */
export function Demo() {
  return (
    <View class="gap-6">
      <VersionDeploy versions={sample.deploy_versions} notes={sample.deploy_notes} stage={1} />
      <VersionDeploy versions={sample.deploy_versions} notes={sample.deploy_notes} stage={2} variant="numbered" />
    </View>
  );
}
