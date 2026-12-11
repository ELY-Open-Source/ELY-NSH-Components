import { View } from "nsh";
import { LabelingQueue } from "ely/ai";
import { sample } from "../samples/ai";

/** 2598 LabelingQueue: labeling one item after another: how many are done of the queue, the item, the labels to pick, and keys to skip or submit. */
export function Demo() {
  return (
    <View class="gap-6">
      <LabelingQueue item={sample.lq_item} labels={sample.lq_labels} done={41} total={200} />
      <LabelingQueue item={sample.lq_item_2} labels={sample.lq_tags} done={12} total={80} variant="multi" />
    </View>
  );
}
