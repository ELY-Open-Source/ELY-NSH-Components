import { View } from "nsh";
import { WavetableView } from "ely/audio";
import { sample } from "../samples/audio";

/** 1317 WavetableView: a wavetable: the table picker, the frame count, the wave of the frame in use, and a slider to scan through the frames. */
export function Demo() {
  return (
    <View class="gap-6">
      <WavetableView tables={sample.wavetables} frames={sample.wave_frames} position={2} />
      <WavetableView tables={sample.wavetables} table={1} frames={sample.wave_frames} variant="bars" />
    </View>
  );
}
