import { View } from "nsh";
import { WorkflowAutomation } from "ely/saas";
import { sample } from "../samples/saas";

/** 1134 WorkflowAutomation: a rule that acts on its own: when it fires, the conditions that must hold, the steps it then takes in order, and a switch to run it. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkflowAutomation triggers={sample.triggers} fields={sample.rule_fields} operators={sample.rule_operators} steps={sample.rule_steps} />
      <WorkflowAutomation triggers={sample.triggers} fields={sample.rule_fields} operators={sample.rule_operators} steps={[]} variant="rows" />
    </View>
  );
}
