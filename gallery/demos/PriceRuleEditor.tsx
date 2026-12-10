import { View } from "nsh";
import { PriceRuleEditor } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0690 PriceRuleEditor: a price rule: which products it hits as a built query, the cut in percent, the dates it runs and a switch to turn it on; saved with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PriceRuleEditor fields={sample.rule_fields} percent={15} />
      <PriceRuleEditor fields={sample.rule_fields} percent={30} variant="single" />
    </View>
  );
}
