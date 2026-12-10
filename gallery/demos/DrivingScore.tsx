import { View } from "nsh";
import { DrivingScore } from "ely/car";

/** 1722 DrivingScore: the driving score as a ring, and a radar of how smooth the acceleration, braking, cornering and speed were. */
export function Demo() {
  return (
    <View class="gap-6">
      <DrivingScore score={86} parts={[4, 3, 5, 4]} />
      <DrivingScore score={64} parts={[2, 3, 3, 2]} variant="outline" />
    </View>
  );
}
