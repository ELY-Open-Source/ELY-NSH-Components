import { View } from "nsh";
import { CouponInput } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0632 CouponInput: a code typed and applied while the key works; once it holds, it sits as a removable tag, and a refused code shows why under the box. */
export function Demo() {
  return (
    <View class="gap-6">
      <CouponInput />
      <CouponInput applied={sample.coupon} variant="ink" />
      <CouponInput error={sample.coupon_error} />
    </View>
  );
}
