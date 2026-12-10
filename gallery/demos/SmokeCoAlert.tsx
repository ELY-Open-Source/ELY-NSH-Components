import { View } from "nsh";
import { SmokeCoAlert } from "ely/home";

/** 1549 SmokeCoAlert: the smoke and carbon monoxide alarm: the CO reading on a gauge, and a danger alert to silence while smoke is found. */
export function Demo() {
  return (
    <View class="gap-6">
      <SmokeCoAlert room="Kitchen" ppm={4} />
      <SmokeCoAlert room="Hallway" ppm={42} breached variant="ink" />
    </View>
  );
}
