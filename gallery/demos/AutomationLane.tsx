import { View } from "nsh";
import { AutomationLane } from "ely/audio";
import { sample } from "../samples/audio";

/** 1277 AutomationLane: a lane that moves one setting over time: the setting picker, read or write mode, and the curve to draw. */
export function Demo() {
  return (
    <View class="gap-6">
      <AutomationLane parameters={sample.automation_params} points={sample.automation_points} />
      <AutomationLane parameters={sample.automation_params} parameter={1} points={sample.automation_points} variant="dots" />
    </View>
  );
}
