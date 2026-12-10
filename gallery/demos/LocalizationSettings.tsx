import { View } from "nsh";
import { LocalizationSettings } from "ely/saas";
import { sample } from "../samples/saas";

/** 1136 LocalizationSettings: how a workspace speaks and writes figures: the default language, the others offered, how dates and numbers read, and the first day of the week, with a sample line in the chosen formats. */
export function Demo() {
  return (
    <View class="gap-6">
      <LocalizationSettings languages={sample.languages} dates={sample.date_formats} numbers={sample.number_formats} />
      <LocalizationSettings languages={sample.languages} dates={sample.date_formats} numbers={sample.number_formats} variant="quiet" size="large" />
    </View>
  );
}
