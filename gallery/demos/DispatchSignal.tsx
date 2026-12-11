import { View } from "nsh";
import { DispatchSignal } from "ely/energy";
import { sample } from "../samples/energy";

/** 2349 DispatchSignal: the regulation signal: its shape on a scope, the power asked for now, and a lamp while the battery follows it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DispatchSignal samples={sample.agc} setpoint="-420" lit={true} />
      <DispatchSignal samples={sample.agc} setpoint="1180" variant="outline" />
    </View>
  );
}
