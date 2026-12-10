import { View } from "nsh";
import { ProcessMimic } from "ely/industry";
import { sample } from "../samples/industry";

/** 2185 ProcessMimic: the process as a flow diagram: each unit with the flows between them, and a status strip naming each unit's state. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProcessMimic units={sample.units} flows={[[0, 42, 0, 0, 0], [0, 0, 38, 0, 0], [0, 0, 0, 30, 6], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0]]} states={sample.unit_states} />
      <ProcessMimic units={sample.units} flows={[[0, 20, 0, 0, 0], [0, 0, 18, 0, 0], [0, 0, 0, 15, 2], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0]]} states={sample.unit_states} variant="ruled" />
    </View>
  );
}
