import { View } from "nsh";
import { InteractiveSimulation } from "ely/education";

/** 0946 InteractiveSimulation: a thrown ball to experiment with: sliders for launch angle and speed, the path it takes drawn as it changes, and its range, height and flight time read out. */
export function Demo() {
  return (
    <View class="gap-6">
      <InteractiveSimulation angle={45} speed={20} />
      <InteractiveSimulation angle={30} speed={25} variant="area" />
    </View>
  );
}
