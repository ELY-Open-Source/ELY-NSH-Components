import { View } from "nsh";
import { ShiftHandoff } from "ely/medical";
import { sample } from "../samples/medical";

/** 0866 ShiftHandoff: handing a patient over at shift change: the patient picked, situation, background, assessment and recommendation written in turn, and a key to hand off. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShiftHandoff patients={sample.beds.slice(0, 4)} />
      <ShiftHandoff patients={sample.beds.slice(0, 4)} variant="bare" />
    </View>
  );
}
