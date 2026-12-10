import { View } from "nsh";
import { PidFaceplate } from "ely/industry";

/** 2193 PidFaceplate: a PID loop's faceplate: process value, setpoint and output as readings, the process value as a bar, the setpoint to drag, the loop mode, and the tuning gains. */
export function Demo() {
  return (
    <View class="gap-6">
      <PidFaceplate tag="FIC-12" pv={48.2} sp={50} out={61.7} gains={[1.2, 0.35, 0.05]} mode={1} />
      <PidFaceplate tag="TIC-40" pv={71.0} sp={70} out={38.4} gains={[2.5, 0.8, 0.2]} mode={2} variant="paper" />
    </View>
  );
}
