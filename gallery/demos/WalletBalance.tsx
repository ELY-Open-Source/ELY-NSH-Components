import { View } from "nsh";
import { WalletBalance } from "ely/media";

/** 2051 WalletBalance: a creator wallet: the balance, its trace over recent weeks, set top-up amounts, and keys to top up or send to the bank. */
export function Demo() {
  return (
    <View class="gap-6">
      <WalletBalance balance={312.4} currency="USD" trend={[120, 160, 210, 180, 260, 312]} amounts={["$10", "$25", "$50"]} />
      <WalletBalance balance={48} currency="EUR" trend={[80, 60, 72, 55, 48]} amounts={["€10", "€20"]} variant="bars" />
    </View>
  );
}
