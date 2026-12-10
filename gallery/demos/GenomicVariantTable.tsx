import { View } from "nsh";
import { GenomicVariantTable } from "ely/medical";
import { sample } from "../samples/medical";

/** 0890 GenomicVariantTable: the variants found in a genetic test: gene, change, zygosity and classification in rows, found by gene, narrowed by class from pathogenic to benign. */
export function Demo() {
  return (
    <View class="gap-6">
      <GenomicVariantTable rows={sample.variants} />
      <GenomicVariantTable rows={sample.variants} variant="ledger" />
    </View>
  );
}
