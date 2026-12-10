import { View } from "nsh";
import { TransferTemplateList } from "ely/banking";
import { sample } from "../samples/banking";

/** 0512 TransferTemplateList: saved transfers as cards, payee and amount on each, used with a press; a new template one key below. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransferTemplateList titles={sample.template_titles} meta={sample.template_meta} />
      <TransferTemplateList titles={sample.template_titles} meta={sample.template_meta} variant="masonry" />
    </View>
  );
}
