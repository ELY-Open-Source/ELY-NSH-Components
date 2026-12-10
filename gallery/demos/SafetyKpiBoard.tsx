import { View } from "nsh";
import { SafetyKpiBoard } from "ely/industry";
import { sample } from "../samples/industry";

/** 2275 SafetyKpiBoard: the safety board: days without a lost-time injury on big wheels, the recordable and lost-time rates with near misses, and the trend of incidents. */
export function Demo() {
  return (
    <View class="gap-6">
      <SafetyKpiBoard days={214} figures={sample.safety_figures} trend={[3, 2, 2, 1, 0, 1, 0]} />
      <SafetyKpiBoard days={38} figures={sample.safety_figures} trend={[1, 0, 2, 3, 1, 2, 1]} variant="ink" />
    </View>
  );
}
