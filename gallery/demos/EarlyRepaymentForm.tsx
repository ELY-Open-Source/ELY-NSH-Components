import { View } from "nsh";
import { EarlyRepaymentForm } from "ely/banking";

/** 0558 EarlyRepaymentForm: paying a loan off early: an extra sum on a slider, a shorter term or a smaller payment as cards, the interest saved worked out, any penalty noted. */
export function Demo() {
  return (
    <View class="gap-6">
      <EarlyRepaymentForm balance={18420} rate={6.4} months={38} penalty={1} />
      <EarlyRepaymentForm balance={18420} rate={6.4} months={38} penalty={0} variant="bare" />
    </View>
  );
}
