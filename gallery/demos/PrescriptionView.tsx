import { View } from "nsh";
import { PrescriptionView } from "ely/medical";
import { sample } from "../samples/medical";

/** 0898 PrescriptionView: a prescription as issued: prescriber, date, medicine, directions, quantity and refills set out, its code for the pharmacy to scan, and a key to send it to a pharmacy. */
export function Demo() {
  return (
    <View class="gap-6">
      <PrescriptionView rx="RX-2026-04812" details={sample.rx_details} />
      <PrescriptionView rx="RX-2026-04813" details={sample.rx_details} variant="cells" />
    </View>
  );
}
