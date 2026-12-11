import { View } from "nsh";
import { PiiRedaction } from "ely/ai";
import { sample } from "../samples/ai";

/** 2627 PiiRedaction: hiding personal data: the kinds of data to hide, how many were found, and the text before and after side by side. */
export function Demo() {
  return (
    <View class="gap-6">
      <PiiRedaction text={sample.pii_text} found={sample.pii_found} kinds={sample.pii_kinds} />
      <PiiRedaction text={sample.pii_text} found={sample.pii_found} kinds={sample.pii_kinds} variant="rows" />
    </View>
  );
}
