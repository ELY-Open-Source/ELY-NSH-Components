import { View } from "nsh";
import { NetWorthCard } from "ely/banking";

/** 0484 NetWorthCard: net worth with its change and trend, assets and liabilities beside it, and how much of the assets the debts take. */
export function Demo() {
  return (
    <View class="gap-6">
      <NetWorthCard assets={412800} liabilities={186240.5} change="+2.4%" trend={[211, 214, 219, 222, 226.6]} currency="USD" />
      <NetWorthCard assets={412800} liabilities={186240.5} change="-0.6%" trend={[229, 228, 227.5, 226.6]} currency="USD" variant="ink" />
    </View>
  );
}
