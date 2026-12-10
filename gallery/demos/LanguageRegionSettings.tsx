import { View } from "nsh";
import { LanguageRegionSettings } from "ely/finance";
import { sample } from "../samples/finance";

/** 0473 LanguageRegionSettings: language, region, time zone and number and date formats, a live sample below showing how figures will read. */
export function Demo() {
  return (
    <View class="gap-6">
      <LanguageRegionSettings languages={sample.languages} regions={sample.regions} zones={sample.zones} />
      <LanguageRegionSettings languages={sample.languages} regions={sample.regions} zones={sample.zones} variant="quiet" size="small" />
    </View>
  );
}
