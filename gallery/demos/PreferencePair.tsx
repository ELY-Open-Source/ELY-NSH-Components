import { View } from "nsh";
import { PreferencePair } from "ely/ai";
import { sample } from "../samples/ai";

/** 2599 PreferencePair: picking the better of two answers: both side by side, the choice of A, a tie or B, a reason, and a key to submit. */
export function Demo() {
  return (
    <View class="gap-6">
      <PreferencePair prompt={sample.pp_prompt} answers={sample.pp_answers} />
      <PreferencePair prompt={sample.pp_prompt} answers={sample.pp_answers} variant="rows" />
    </View>
  );
}
