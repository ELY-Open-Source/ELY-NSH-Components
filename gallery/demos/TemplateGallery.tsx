import { View } from "nsh";
import { TemplateGallery } from "ely/home";
import { sample } from "../samples/home";

/** 1590 TemplateGallery: ready-made automations by category, each with what it does, to start from. */
export function Demo() {
  return (
    <View class="gap-6">
      <TemplateGallery categories={sample.template_categories} counts={sample.template_counts} templates={sample.templates} descriptions={sample.template_descriptions} />
      <TemplateGallery categories={sample.template_categories} counts={sample.template_counts} templates={sample.templates} descriptions={sample.template_descriptions} variant="open" />
    </View>
  );
}
