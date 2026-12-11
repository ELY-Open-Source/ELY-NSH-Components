import { View } from "nsh";
import { ThinkingIndicator } from "ely/ai";
import { sample } from "../samples/ai";

/** 2530 ThinkingIndicator: the agent at work: a spinner, the step it is on, and the seconds it has spent. */
export function Demo() {
  return (
    <View class="gap-6">
      <ThinkingIndicator phase={sample.think_phase} elapsed={4.2} />
      <ThinkingIndicator phase={sample.think_phase_2} elapsed={12.8} variant="dots" />
    </View>
  );
}
