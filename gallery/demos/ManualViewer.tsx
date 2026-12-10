import { View } from "nsh";
import { ManualViewer } from "ely/car";
import { sample } from "../samples/car";

/** 1725 ManualViewer: the owner's manual: its chapters down a ruled column, the one open marked, and the pages to read through. */
export function Demo() {
  return (
    <View class="gap-6">
      <ManualViewer chapters={sample.manual_chapters} levels={sample.manual_levels} pages={sample.manual_pages} page={0} />
      <ManualViewer chapters={sample.manual_chapters} levels={sample.manual_levels} pages={sample.manual_pages} page={1} variant="single" />
    </View>
  );
}
