import { View } from "nsh";
import { CardDisplay } from "ely/banking";
import { sample } from "../samples/banking";

/** 0513 CardDisplay: a bank card drawn flat at card proportions: the bank's mark and network, the masked number in a window, holder and expiry. */
export function Demo() {
  return (
    <View class="gap-6">
      <CardDisplay bank={sample.bank} network="VISA" last4="4821" holder={sample.holder} expiry="09/29" />
      <CardDisplay bank={sample.bank} network="MASTERCARD" last4="1907" holder={sample.holder} expiry="03/28" variant="plain" size="large" />
    </View>
  );
}
