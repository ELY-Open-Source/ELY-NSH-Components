import { View } from "nsh";
import { OutputDevicePicker } from "ely/audio";
import { sample } from "../samples/audio";

/** 1378 OutputDevicePicker: where the sound comes out: the devices with their kind, a dot for the one connected, and that device's volume. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutputDevicePicker devices={sample.output_devices} kinds={sample.output_kinds} value={1} volume={0.6} />
      <OutputDevicePicker devices={sample.output_devices} kinds={sample.output_kinds} volume={0.3} variant="meter" />
    </View>
  );
}
