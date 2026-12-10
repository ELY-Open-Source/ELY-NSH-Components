import { View } from "nsh";
import { CouponCenter } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0667 CouponCenter: every coupon on offer, filtered by kind on a strip, as cards that fold to the width; a card's key claims it and turns to claimed. */
export function Demo() {
  return (
    <View class="gap-6">
      <CouponCenter values={sample.coupon_values} conditions={sample.coupon_conditions} kinds={[1, 2, 3, 1]} />
      <CouponCenter values={sample.coupon_values} conditions={sample.coupon_conditions} kinds={[1, 2, 3, 1]} variant="rail" />
    </View>
  );
}
