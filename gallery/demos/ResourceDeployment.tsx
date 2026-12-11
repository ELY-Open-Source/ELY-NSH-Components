import { View } from "nsh";
import { ResourceDeployment } from "ely/gov";
import { sample } from "../samples/gov";

/** 2453 ResourceDeployment: sending resources: what is free and out for each kind in bars, then the kind, how many and where to send them, and a send key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResourceDeployment resources={sample.resources} free={[6, 12, 3, 40]} out={[2, 4, 1, 25]} sites={sample.deploy_sites} />
      <ResourceDeployment resources={sample.resources} free={[6, 12, 3, 40]} out={[2, 4, 1, 25]} sites={sample.deploy_sites} variant="stacked" />
    </View>
  );
}
