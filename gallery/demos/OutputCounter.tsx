import { View } from "nsh";
import { OutputCounter } from "ely/industry";

/** 2226 OutputCounter: parts made against the plan: the count on wheels, the share of the target on a ring, and the rate per hour. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutputCounter count={612} target={800} rate={76} />
      <OutputCounter count={1184} target={1100} rate={142} variant="ink" />
    </View>
  );
}
