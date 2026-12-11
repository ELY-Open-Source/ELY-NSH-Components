import { View } from "nsh";
import { DispatchInstruction } from "ely/energy";
import { sample } from "../samples/energy";

/** 2309 DispatchInstruction: an instruction from dispatch to a plant: the target output, the time it takes effect, a note, and keys to acknowledge or reject it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DispatchInstruction unit={sample.dispatch_unit} target="380" at={1765101600000} note={sample.dispatch_note} />
      <DispatchInstruction unit={sample.dispatch_unit} target="0" at={1765098000000} note={sample.dispatch_note} variant="rail" />
    </View>
  );
}
