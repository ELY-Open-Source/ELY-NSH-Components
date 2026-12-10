import { View } from "nsh";
import { GatePanel } from "ely/audio";
import { sample } from "../samples/audio";

/** 1354 GatePanel: a noise gate: the signal on a scope, the threshold that opens it, a lamp lit while it is open, and how far it closes. */
export function Demo() {
  return (
    <View class="gap-6">
      <GatePanel samples={sample.kick_wave} threshold={-38} open range={40} />
      <GatePanel samples={sample.kick_wave} threshold={-52} range={18} variant="outline" />
    </View>
  );
}
