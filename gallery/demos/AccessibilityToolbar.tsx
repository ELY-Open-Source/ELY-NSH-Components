import { View } from "nsh";
import { AccessibilityToolbar } from "ely/gov";

/** 2430 AccessibilityToolbar: the accessibility bar: the text size in three steps, and keys for high contrast, reading aloud and pausing motion. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccessibilityToolbar scale={1} contrast={false} speech={false} still={false} />
      <AccessibilityToolbar scale={2} contrast={true} speech={true} still={true} variant="accent" />
    </View>
  );
}
