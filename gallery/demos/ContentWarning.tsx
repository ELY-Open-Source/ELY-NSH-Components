import { View } from "nsh";
import { ContentWarning } from "ely/social";
import { sample } from "../samples/social";

/** 1879 ContentWarning: a post held behind a hatched screen with the reason it may upset, a show key that lifts the screen, and a hide key to lay it back. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContentWarning reason={sample.warning_reason} text={sample.post_text} />
      <ContentWarning reason={sample.warning_reason} text={sample.post_text} variant="dim" />
    </View>
  );
}
