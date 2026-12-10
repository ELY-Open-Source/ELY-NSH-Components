import { View } from "nsh";
import { UnlockScanner } from "ely/travel";

/** 1769 UnlockScanner: unlocking by its code: a viewfinder that scans the QR code, the flash, and a field to type the code instead. */
export function Demo() {
  return (
    <View class="gap-6">
      <UnlockScanner />
      <UnlockScanner flash={2} variant="photo" />
    </View>
  );
}
