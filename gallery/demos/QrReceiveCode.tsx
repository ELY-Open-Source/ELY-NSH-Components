import { View } from "nsh";
import { QrReceiveCode } from "ely/banking";
import { sample } from "../samples/banking";

/** 0505 QrReceiveCode: a code to be paid by: the account in a QR code that takes the typed amount along, its link copyable and shareable. */
export function Demo() {
  return (
    <View class="gap-6">
      <QrReceiveCode account={sample.pay_link} name={sample.holder} />
      <QrReceiveCode account={sample.pay_link} name={sample.holder} variant="accent" size="small" />
    </View>
  );
}
