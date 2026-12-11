import { View } from "nsh";
import { TemplateMarketplace } from "ely/ai";
import { sample } from "../samples/ai";

/** 2617 TemplateMarketplace: workflow templates to start from: a search by category, a card for each template with its uses, and pages of more. */
export function Demo() {
  return (
    <View class="gap-6">
      <TemplateMarketplace categories={sample.tpl_categories} titles={sample.tpl_titles} uses={sample.tpl_uses} pages={6} />
      <TemplateMarketplace categories={sample.tpl_categories} titles={sample.tpl_titles} uses={sample.tpl_uses} pages={6} variant="masonry" />
    </View>
  );
}
