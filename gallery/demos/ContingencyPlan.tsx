import { View } from "nsh";
import { ContingencyPlan } from "ely/gov";
import { sample } from "../samples/gov";

/** 2466 ContingencyPlan: a contingency plan: its name and version, the response level to read, that level's actions with who owns each, and a guarded key to activate it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContingencyPlan plan={sample.plan} version="v4" actions={sample.plan_actions} owners={sample.plan_owners} />
      <ContingencyPlan plan={sample.plan} version="v4" actions={sample.plan_actions} owners={sample.plan_owners} variant="plain" />
    </View>
  );
}
