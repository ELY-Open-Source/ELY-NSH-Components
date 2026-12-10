import { View } from "nsh";
import { ResourceList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1235 ResourceList: a project's cloud resources: a find field, chips to keep some kinds, the resources as a table of name, kind, region and state, and a count of what shows. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResourceList names={sample.resources} kinds={sample.resource_kinds} regions={sample.resource_regions} states={sample.resource_states} />
      <ResourceList names={sample.resources} kinds={sample.resource_kinds} regions={sample.resource_regions} states={sample.resource_states} variant="ledger" />
    </View>
  );
}
