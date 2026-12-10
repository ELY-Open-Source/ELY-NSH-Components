import { View } from "nsh";
import { UsageQuotaBar } from "ely/saas";
import { sample } from "../samples/saas";

/** 1069 UsageQuotaBar: how much of a plan is used: a bar per resource with its use against the limit, and a banner that warns once any passes four fifths with a key to upgrade. */
export function Demo() {
  return (
    <View class="gap-6">
      <UsageQuotaBar resources={sample.resources} used={sample.resource_used} limits={sample.resource_limits} units={sample.resource_units} />
      <UsageQuotaBar resources={sample.resources} used={sample.resource_used} limits={sample.resource_limits} units={sample.resource_units} variant="cells" />
    </View>
  );
}
