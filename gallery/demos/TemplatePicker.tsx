import { View } from "nsh";
import { TemplatePicker } from "ely/media";
import { sample } from "../samples/media";

/** 2028 TemplatePicker: starting from a template: the templates as cards in a grid or masonry, a category filter, and the chosen one's preview with a use key. */
export function Demo() {
  return (
    <View class="gap-6">
      <TemplatePicker names={sample.templates} kinds={sample.template_kinds} previews={[sample.frame, sample.frame, sample.frame, sample.frame]} />
      <TemplatePicker names={sample.templates} kinds={sample.template_kinds} previews={[sample.frame, sample.frame, sample.frame, sample.frame]} variant="masonry" />
    </View>
  );
}
