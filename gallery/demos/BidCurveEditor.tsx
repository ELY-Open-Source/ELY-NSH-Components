import { View } from "nsh";
import { BidCurveEditor } from "ely/energy";

/** 2359 BidCurveEditor: a bid curve: the price-quantity curve to drag point by point or start from a preset, and a key to submit it. */
export function Demo() {
  return (
    <View class="gap-6">
      <BidCurveEditor points={[0, 0.05, 0.3, 0.2, 0.6, 0.45, 1, 0.9]} />
      <BidCurveEditor points={[0, 0.1, 0.5, 0.5, 1, 0.7]} variant="dots" />
    </View>
  );
}
