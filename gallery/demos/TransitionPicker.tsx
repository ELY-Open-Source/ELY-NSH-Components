import { View } from "nsh";
import { TransitionPicker } from "ely/video";
import { sample } from "../samples/video";

/** 1395 TransitionPicker: the transitions to put on a cut as cards with their kind, the length to drag, and where it sits on the cut. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransitionPicker names={sample.transitions} kinds={sample.transition_kinds} seconds={1} />
      <TransitionPicker names={sample.transitions} kinds={sample.transition_kinds} seconds={0.5} variant="masonry" />
    </View>
  );
}
