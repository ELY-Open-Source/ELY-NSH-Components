import { View } from "nsh";
import { QrPairing } from "ely/home";

/** 1598 QrPairing: pairing by the QR code on the device: the camera to scan it, or its setup code typed in. */
export function Demo() {
  return (
    <View class="gap-6">
      <QrPairing src="" code="" />
      <QrPairing src="" code="3497-011-2847" variant="scan" />
    </View>
  );
}
