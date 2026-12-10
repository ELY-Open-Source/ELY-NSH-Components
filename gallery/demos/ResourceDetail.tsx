import { View } from "nsh";
import { ResourceDetail } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1236 ResourceDetail: one cloud resource: its name and state, a split key for its actions, and a switch between its facts and its recent activity on a rail. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResourceDetail name={sample.resource_name} terms={sample.resource_terms} details={sample.resource_details} activity={sample.resource_activity} times={sample.resource_times} />
      <ResourceDetail name={sample.resource_name} state={2} terms={sample.resource_terms} details={sample.resource_details} activity={sample.resource_activity} times={sample.resource_times} variant="cells" />
    </View>
  );
}
