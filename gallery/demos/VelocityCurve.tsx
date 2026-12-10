import { View } from "nsh";
import { VelocityCurve } from "ely/audio";

/** 1324 VelocityCurve: how hard playing maps to loudness: the curve from played to sent velocity with presets, a slider to try a velocity, and the velocity it sends. */
export function Demo() {
  return (
    <View class="gap-6">
      <VelocityCurve points={[0, 0, 0.5, 0.7, 1, 1]} />
      <VelocityCurve points={[0, 0, 1, 1]} variant="dots" />
    </View>
  );
}
