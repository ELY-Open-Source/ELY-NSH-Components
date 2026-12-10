import { View } from "nsh";
import { OscillatorSection } from "ely/audio";
import { sample } from "../samples/audio";

/** 1312 OscillatorSection: one oscillator: its wave shape, coarse and fine tuning on a double knob, its level as a fader, and a lamp while it sounds. */
export function Demo() {
  return (
    <View class="gap-6">
      <OscillatorSection waves={sample.wave_shapes} wave={1} coarse={0.5} fine={0.52} level={0.8} />
      <OscillatorSection waves={sample.wave_shapes} wave={3} coarse={0.62} fine={0.5} level={0.5} variant="ink" />
    </View>
  );
}
