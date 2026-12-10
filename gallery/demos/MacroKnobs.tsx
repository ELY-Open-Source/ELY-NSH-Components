import { View } from "nsh";
import { MacroKnobs } from "ely/audio";
import { sample } from "../samples/audio";

/** 1319 MacroKnobs: eight macro controls that each move several settings: a readout of the macro in focus against its saved value, the knobs in a grid, and a key to go back to the saved values. */
export function Demo() {
  return (
    <View class="gap-6">
      <MacroKnobs names={sample.macro_names} values={sample.macro_values} stored={sample.macro_stored} />
      <MacroKnobs names={sample.macro_names} values={sample.macro_values} stored={sample.macro_stored} variant="paper" />
    </View>
  );
}
