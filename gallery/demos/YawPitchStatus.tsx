import { View } from "nsh";
import { YawPitchStatus } from "ely/energy";

/** 2333 YawPitchStatus: yaw and pitch: a knob to set the nacelle's heading, a lamp while it is misaligned with the wind, and each blade's pitch on a dial. */
export function Demo() {
  return (
    <View class="gap-6">
      <YawPitchStatus yaw={246} wind={243} pitch={[2.1, 2.0, 2.2]} />
      <YawPitchStatus yaw={250} wind={232} pitch={[14.6, 14.9, 14.2]} variant="inverse" />
    </View>
  );
}
