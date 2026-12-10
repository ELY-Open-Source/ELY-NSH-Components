import { View } from "nsh";
import { EfficiencyTips } from "ely/car";

/** 1709 EfficiencyTips: ways to go further, a page each with a step meter, to swipe through and skip. */
export function Demo() {
  return (
    <View class="gap-6">
      <EfficiencyTips page={0} />
      <EfficiencyTips page={2} variant="ink" />
    </View>
  );
}
