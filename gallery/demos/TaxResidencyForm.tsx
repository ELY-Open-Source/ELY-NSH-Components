import { View } from "nsh";
import { TaxResidencyForm } from "ely/banking";
import { sample } from "../samples/banking";

/** 0574 TaxResidencyForm: a tax residency declaration: citizen of the US or not, every country of residence with its tax number, signed to certify. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaxResidencyForm countries={sample.countries} />
      <TaxResidencyForm countries={sample.countries} variant="bare" size="small" />
    </View>
  );
}
