import { View } from "nsh";
import { LanguageSwitcher } from "ely/gov";
import { sample } from "../samples/gov";

/** 2431 LanguageSwitcher: choosing the language: a field to find one, and the languages by their own names with the name in the current language under each. */
export function Demo() {
  return (
    <View class="gap-6">
      <LanguageSwitcher natives={sample.language_natives} names={sample.language_names} value={0} />
      <LanguageSwitcher natives={sample.language_natives} names={sample.language_names} value={0} variant="card" />
    </View>
  );
}
