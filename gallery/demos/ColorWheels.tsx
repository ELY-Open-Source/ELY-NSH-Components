import { View } from "nsh";
import { ColorWheels } from "ely/video";

/** 1406 ColorWheels: the lift, gamma and gain wheels: a pad to push each one's color and a knob under it for its level. */
export function Demo() {
  return (
    <View class="gap-6">
      <ColorWheels values={[0.46, 0.52, 0.5, 0.5, 0.55, 0.47]} levels={[-0.1, 0.05, 0.2]} />
      <ColorWheels values={[0.5, 0.5, 0.48, 0.53, 0.5, 0.5]} levels={[0, 0, 0]} variant="scope" />
    </View>
  );
}
