import { View } from "nsh";
import { TapeMachineView } from "ely/audio";
import { sample } from "../samples/audio";

/** 1346 TapeMachineView: a tape machine: the reels turning with play, stop, rewind and fast forward and the tape speed, the counter, and the VU meters. */
export function Demo() {
  return (
    <View class="gap-6">
      <TapeMachineView position={92} length={1800} speeds={sample.tape_speeds} levels={[-2, -3]} />
      <TapeMachineView position={640} length={2700} speeds={sample.tape_speeds} levels={[-8, -6]} variant="ink" />
    </View>
  );
}
