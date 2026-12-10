import { View } from "nsh";
import { DispenseVerify } from "ely/medical";
import { sample } from "../samples/medical";

/** 0904 DispenseVerify: the last check before handing over a medicine: the pack's barcode typed or scanned and matched to the prescription on a lamp, the five rights ticked, and a key to verify once all agree. */
export function Demo() {
  return (
    <View class="gap-6">
      <DispenseVerify expected="7046261234567" medicine={sample.reminder_med} />
      <DispenseVerify expected="7046261234567" medicine={sample.reminder_med} variant="card" />
    </View>
  );
}
