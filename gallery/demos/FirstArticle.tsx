import { View } from "nsh";
import { FirstArticle } from "ely/industry";
import { sample } from "../samples/industry";

/** 2250 FirstArticle: first article inspection: the part and drawing, each characteristic's result against its specification, a signature to approve, and keys to approve or reject. */
export function Demo() {
  return (
    <View class="gap-6">
      <FirstArticle part="Bracket B-12" drawing="DWG-12 Rev C" rows={sample.fai_rows} />
      <FirstArticle part="Housing H-4" drawing="DWG-40 Rev A" rows={sample.fai_rows} variant="grid" />
    </View>
  );
}
