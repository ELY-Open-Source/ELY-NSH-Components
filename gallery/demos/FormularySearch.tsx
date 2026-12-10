import { View } from "nsh";
import { FormularySearch } from "ely/medical";
import { sample } from "../samples/medical";

/** 0905 FormularySearch: looking up the formulary: a medicine found by name and narrowed by tier, each row with tier, prior authorisation and quantity limit, and the picked one's terms set out below. */
export function Demo() {
  return (
    <View class="gap-6">
      <FormularySearch rows={sample.formulary} />
      <FormularySearch rows={sample.formulary} variant="striped" />
    </View>
  );
}
