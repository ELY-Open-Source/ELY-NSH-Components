import { View } from "nsh";
import { SignalTiming } from "ely/gov";
import { sample } from "../samples/gov";

/** 2471 SignalTiming: a junction's signal timing: the phase to tune, its green time on a slider, the whole cycle in a stacked bar, and a key to send the plan. */
export function Demo() {
  return (
    <View class="gap-6">
      <SignalTiming junction="5th and Main" phases={sample.phases} greens={[40, 12, 30, 10]} />
      <SignalTiming junction="5th and Main" phases={sample.phases} greens={[40, 12, 30, 10]} variant="steps" />
    </View>
  );
}
