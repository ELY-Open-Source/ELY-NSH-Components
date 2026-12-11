import { View } from "nsh";
import { GuardrailRules } from "ely/ai";
import { sample } from "../samples/ai";

/** 2626 GuardrailRules: the guardrails on an agent: each rule to turn on with what it checks, what happens when one trips, and a key to add a rule. */
export function Demo() {
  return (
    <View class="gap-6">
      <GuardrailRules rules={sample.guard_rules} notes={sample.guard_notes} enabled={sample.guard_on} action={0} />
      <GuardrailRules rules={sample.guard_rules} notes={sample.guard_notes} enabled={sample.guard_on} action={1} variant="card" />
    </View>
  );
}
