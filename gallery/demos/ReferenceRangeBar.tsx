import { View } from "nsh";
import { ReferenceRangeBar } from "ely/medical";

/** 0877 ReferenceRangeBar: where a result sits against its reference range: the range drawn as a band on a rail, the result as a marker on a rail of the same span, and the value with its unit. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReferenceRangeBar value={5.9} low={3.5} high={5} min={2} max={7} unit="mmol/L" />
      <ReferenceRangeBar value={139} low={135} high={145} min={120} max={160} unit="mmol/L" size="large" />
    </View>
  );
}
