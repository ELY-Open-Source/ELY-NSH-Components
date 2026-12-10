import { View } from "nsh";
import { AutomationFlow } from "ely/home";

/** 1587 AutomationFlow: an automation drawn as a flow: trigger, condition, delay and action blocks wired in a chain, with how many blocks and wires it has. */
export function Demo() {
  return (
    <View class="gap-6">
      <AutomationFlow />
      <AutomationFlow variant="blueprint" />
    </View>
  );
}
