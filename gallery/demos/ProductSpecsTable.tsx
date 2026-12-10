import { View } from "nsh";
import { ProductSpecsTable } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0597 ProductSpecsTable: a product's specifications in groups chosen on a strip, each group's specs as term and value pairs. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductSpecsTable groups={sample.spec_groups} counts={sample.spec_counts} terms={sample.spec_terms} details={sample.spec_details} />
      <ProductSpecsTable groups={sample.spec_groups} counts={sample.spec_counts} terms={sample.spec_terms} details={sample.spec_details} variant="cells" />
    </View>
  );
}
