import { View } from "nsh";
import { CheckpointList } from "ely/gov";
import { sample } from "../samples/gov";

/** 2498 CheckpointList: the road checkpoints: open, closed or all, and each checkpoint as a card with its road and vehicles checked today. */
export function Demo() {
  return (
    <View class="gap-6">
      <CheckpointList checkpoints={sample.checkpoints} roads={sample.checkpoint_roads} open={[0, 1, 3]} checked={[320, 145, 0, 88]} />
      <CheckpointList checkpoints={sample.checkpoints} roads={sample.checkpoint_roads} open={[0, 1, 3]} checked={[320, 145, 0, 88]} variant="masonry" />
    </View>
  );
}
