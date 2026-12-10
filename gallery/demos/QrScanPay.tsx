import { View } from "nsh";
import { QrScanPay } from "ely/banking";
import { sample } from "../samples/banking";

/** 0506 QrScanPay: paying by scanning: the viewfinder framed for a code; once read, the merchant shows with an amount to pay. */
export function Demo() {
  return (
    <View class="gap-6">
      <QrScanPay merchant={sample.merchant} src="" />
      <QrScanPay merchant={sample.merchant} src="" variant="photo" />
    </View>
  );
}
