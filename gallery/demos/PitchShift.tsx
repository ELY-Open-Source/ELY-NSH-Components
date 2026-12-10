import { View } from "nsh";
import { PitchShift } from "ely/audio";

/** 1341 PitchShift: moving a sound up or down in pitch: semitones and cents on a double knob, the shift as a big figure, and keeping the voice's formants. */
export function Demo() {
  return (
    <View class="gap-6">
      <PitchShift semitones={-3} cents={12} checked />
      <PitchShift semitones={7} cents={-20} variant="lcd" />
    </View>
  );
}
