import { View } from "nsh";
import { SeoPanel } from "ely/media";
import { sample } from "../samples/media";

/** 2057 SeoPanel: how a story shows in search: the title and description with their lengths against the limits, the slug, the focus phrase, a preview of the result and a score. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeoPanel title={sample.seo_title} description={sample.seo_description} slug={sample.slug} site={sample.site} score={72} />
      <SeoPanel title={sample.seo_title} description={sample.seo_description} slug={sample.slug} site={sample.site} score={41} variant="meter" />
    </View>
  );
}
