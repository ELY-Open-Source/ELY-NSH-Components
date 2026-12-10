import { View } from "nsh";
import { CouponCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0666 CouponCard: a coupon cut like a ticket: the value large, what it needs and when it runs out across a perforated rule, claimed with a key that then latches. */
export function Demo() {
  return (
    <View class="gap-6">
      <CouponCard value={sample.coupon_values[0]} condition={sample.coupon_conditions[0]} expires={sample.coupon_expiry} />
      <CouponCard value={sample.coupon_values[1]} condition={sample.coupon_conditions[1]} expires={sample.coupon_expiry} variant="rule" />
    </View>
  );
}
