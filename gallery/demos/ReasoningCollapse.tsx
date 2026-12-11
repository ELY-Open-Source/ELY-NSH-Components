import { View } from "nsh";
import { ReasoningCollapse } from "ely/ai";
import { sample } from "../samples/ai";

/** 2531 ReasoningCollapse: the agent's reasoning folded away: a header with the seconds it thought and a one-line summary, opening to the steps in order. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReasoningCollapse summary={sample.reason_summary} steps={sample.reason_steps} seconds={12} expanded />
      <ReasoningCollapse summary={sample.reason_summary} steps={sample.reason_steps} seconds={7} variant="card" />
    </View>
  );
}
