import { View } from "nsh";
import { AdvancedControl } from "ely/industry";
import { sample } from "../samples/industry";

/** 2291 AdvancedControl: the advanced controller: off, advisory or closed loop, and each controlled variable's value against its target, one picked to read out. */
export function Demo() {
  return (
    <View class="gap-6">
      <AdvancedControl names={sample.cvs} values={[0.62, 0.48, 0.71, 0.3]} targets={[0.6, 0.5, 0.7, 0.35]} mode={2} />
      <AdvancedControl names={sample.cvs} values={[0.62, 0.48, 0.71, 0.3]} targets={[0.6, 0.5, 0.7, 0.35]} mode={0} variant="paper" />
    </View>
  );
}
