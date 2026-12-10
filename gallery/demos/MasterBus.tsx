import { View } from "nsh";
import { MasterBus } from "ely/audio";

/** 1298 MasterBus: the main output: left and right VU meters, the main fader, the limiter on or off, and the true peak so far. */
export function Demo() {
  return (
    <View class="gap-6">
      <MasterBus levels={[-2, -1.5]} fader={0} peak={-0.8} checked />
      <MasterBus levels={[-6, -7]} fader={-3} peak={-3.4} variant="ink" />
    </View>
  );
}
