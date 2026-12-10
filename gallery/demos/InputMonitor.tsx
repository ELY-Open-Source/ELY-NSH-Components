import { View } from "nsh";
import { InputMonitor } from "ely/audio";
import { sample } from "../samples/audio";

/** 1332 InputMonitor: hearing the input while recording: off, auto or always, the monitor volume with a mute key, and the input level. */
export function Demo() {
  return (
    <View class="gap-6">
      <InputMonitor modes={sample.monitor_modes} mode={1} volume={0.7} level={-14} />
      <InputMonitor modes={sample.monitor_modes} volume={0.4} level={-30} variant="meter" />
    </View>
  );
}
