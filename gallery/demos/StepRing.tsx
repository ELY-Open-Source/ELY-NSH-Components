import { View } from "nsh";
import { StepRing } from "ely/medical";
import { sample } from "../samples/medical";

/** 0913 StepRing: today's steps: a ring filling toward the goal, the count in digit cells, and distance, active minutes and floors on a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <StepRing steps={7412} goal={10000} values={sample.step_values} />
      <StepRing steps={10230} goal={10000} values={sample.step_values} variant="segments" size="large" />
    </View>
  );
}
