import { View } from "nsh";
import { WalletProvisioning } from "ely/banking";
import { sample } from "../samples/banking";

/** 0528 WalletProvisioning: a card added to a phone or watch wallet: the device picked as cards, the issuer's terms ticked, then added with a busy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <WalletProvisioning card={sample.card_name} devices={sample.wallet_devices} />
      <WalletProvisioning card={sample.card_name} devices={sample.wallet_devices} variant="rail" />
    </View>
  );
}
