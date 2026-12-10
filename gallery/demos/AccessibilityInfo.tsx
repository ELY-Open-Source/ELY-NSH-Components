import { View } from "nsh";
import { AccessibilityInfo } from "ely/travel";
import { sample } from "../samples/travel";

/** 1760 AccessibilityInfo: getting through a station without steps: a lamp for each access feature, lit while it works, and a note on where to find help. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccessibilityInfo features={sample.access_features} working={[0, 1, 3]} note={sample.access_note} />
      <AccessibilityInfo features={sample.access_features} working={[0, 2]} note={sample.access_note} variant="ink" />
    </View>
  );
}
