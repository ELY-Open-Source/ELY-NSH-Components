import { View } from "nsh";
import { CorrectionNotice } from "ely/media";
import { sample } from "../samples/media";

/** 1973 CorrectionNotice: a note that a story was changed: what was wrong, what is right, when it was fixed, and a key to see the earlier text. */
export function Demo() {
  return (
    <View class="gap-6">
      <CorrectionNotice wrong={sample.wrong} right={sample.right} time={sample.updated} />
      <CorrectionNotice wrong={sample.wrong} right={sample.right} time={sample.updated} variant="warning" />
    </View>
  );
}
