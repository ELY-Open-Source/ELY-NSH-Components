import { View } from "nsh";
import { QaSection } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0601 QaSection: shoppers' questions narrowed by a search as you type, each with its answer count under it, and a box to ask a new one. */
export function Demo() {
  return (
    <View class="gap-6">
      <QaSection questions={sample.questions} answers={[3, 1, 5, 0]} />
      <QaSection questions={sample.questions} answers={[3, 1, 5, 0]} variant="index" />
    </View>
  );
}
