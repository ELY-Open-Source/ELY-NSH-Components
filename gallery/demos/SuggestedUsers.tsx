import { View } from "nsh";
import { SuggestedUsers } from "ely/social";
import { sample } from "../samples/social";

/** 1898 SuggestedUsers: people you may know, in a row of plates: each avatar, name and why they are suggested, a follow key and a key that drops them. */
export function Demo() {
  return (
    <View class="gap-6">
      <SuggestedUsers names={sample.people} reasons={sample.suggest_reasons} />
      <SuggestedUsers names={sample.people} reasons={sample.suggest_reasons} variant="ink" />
    </View>
  );
}
