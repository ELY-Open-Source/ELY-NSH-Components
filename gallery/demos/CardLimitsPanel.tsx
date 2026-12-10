import { View } from "nsh";
import { CardLimitsPanel } from "ely/banking";

/** 0516 CardLimitsPanel: a card's spending, cash and online limits on sliders up to each ceiling, saved together. */
export function Demo() {
  return (
    <View class="gap-6">
      <CardLimitsPanel values={[2500, 400, 1200]} ceilings={[10000, 1000, 5000]} />
      <CardLimitsPanel values={[2500, 400, 1200]} ceilings={[10000, 1000, 5000]} variant="steps" size="small" />
    </View>
  );
}
