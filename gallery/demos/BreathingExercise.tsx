import { View } from "nsh";
import { BreathingExercise } from "ely/medical";

/** 0924 BreathingExercise: a guided breathing exercise: the pattern and the number of rounds picked, the current phase from inhale to hold on stops, the phase filling on a ring, and a key to start or stop. */
export function Demo() {
  return (
    <View class="gap-6">
      <BreathingExercise phase={0} progress={0.4} done={2} />
      <BreathingExercise phase={2} progress={0.75} done={5} variant="segments" size="large" />
    </View>
  );
}
