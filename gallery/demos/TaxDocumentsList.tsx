import { View } from "nsh";
import { TaxDocumentsList } from "ely/finance";
import { sample } from "../samples/finance";

/** 0463 TaxDocumentsList: tax forms for the year picked, how many are ready on a badge and a note while corrected forms may still come. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaxDocumentsList years={sample.tax_years} forms={sample.tax_forms} sizes={[120000, 64000, 31000]} dates={sample.tax_dates} />
      <TaxDocumentsList years={sample.tax_years} forms={sample.tax_forms} sizes={[120000, 64000, 31000]} dates={sample.tax_dates} value={1} variant="table" />
    </View>
  );
}
