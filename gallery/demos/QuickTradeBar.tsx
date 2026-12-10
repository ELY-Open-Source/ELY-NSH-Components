import { View } from "nsh";
import { QuickTradeBar } from "ely/finance";

/** 0381 QuickTradeBar: one-hold trading: the bid and ask on two hold keys either side of the quantity; holding fires at that price. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuickTradeBar bid={189.3} ask={189.31} qty={100} />
      <QuickTradeBar bid={0.6521} ask={0.6523} qty={10000} size="large" />
    </View>
  );
}
