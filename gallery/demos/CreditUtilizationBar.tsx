import { View } from "nsh";
import { CreditUtilizationBar } from "ely/banking";

/** 0527 CreditUtilizationBar: how much of the credit limit is in use as a scanned bar, a lamp past the advised line, used, limit and left in a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <CreditUtilizationBar used={1840} limit={8000} advised={30} currency="USD" />
      <CreditUtilizationBar used={3900} limit={8000} advised={30} currency="USD" variant="cells" />
    </View>
  );
}
