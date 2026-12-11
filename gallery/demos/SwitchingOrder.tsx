import { View } from "nsh";
import { SwitchingOrder } from "ely/energy";
import { sample } from "../samples/energy";

/** 2308 SwitchingOrder: a switching order: its number, each step with what it does, the step to carry out next, and a held key that carries it out. */
export function Demo() {
  return (
    <View class="gap-6">
      <SwitchingOrder number="SO-118" steps={sample.switching_steps} notes={sample.switching_notes} current={1} />
      <SwitchingOrder number="SO-121" steps={sample.switching_steps} notes={sample.switching_notes} current={0} variant="row" />
    </View>
  );
}
