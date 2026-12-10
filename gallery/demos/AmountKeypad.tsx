import { View } from "nsh";
import { AmountKeypad } from "ely/banking";

/** 0496 AmountKeypad: an amount typed on a keypad into a segment window, two places at most and never past the limit, then confirmed. */
export function Demo() {
  return (
    <View class="gap-6">
      <AmountKeypad currency="USD" max={2500} />
      <AmountKeypad currency="EUR" max={500} variant="solid" size="large" />
    </View>
  );
}
