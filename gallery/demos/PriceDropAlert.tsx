import { View } from "nsh";
import { PriceDropAlert } from "ely/commerce";

/** 0674 PriceDropAlert: watching a price: its history as a trace, the price now, a target price typed in, and a switch to be told when it drops to it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PriceDropAlert price={320} history={[389, 372, 349, 349, 335, 320]} currency="USD" />
      <PriceDropAlert price={320} history={[389, 372, 349, 349, 335, 320]} currency="USD" variant="bars" />
    </View>
  );
}
