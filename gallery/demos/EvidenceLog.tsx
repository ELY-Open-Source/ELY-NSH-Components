import { View } from "nsh";
import { EvidenceLog } from "ely/gov";
import { sample } from "../samples/gov";

/** 2494 EvidenceLog: the evidence log: every item with its tag, where it was found and who holds it, the chosen item's tag as a barcode, and a key to hand it on. */
export function Demo() {
  return (
    <View class="gap-6">
      <EvidenceLog rows={sample.evidence_rows} />
      <EvidenceLog rows={sample.evidence_rows} variant="plate" />
    </View>
  );
}
