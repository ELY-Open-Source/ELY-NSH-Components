import { View } from "nsh";
import { IntersectionView } from "ely/gov";
import { sample } from "../samples/gov";

/** 2472 IntersectionView: a live junction: the camera feed, the queue on each approach on a radar, and which approach has green. */
export function Demo() {
  return (
    <View class="gap-6">
      <IntersectionView junction="5th and Main" camera="asset:/gallery/assets/scope.mp4" approaches={sample.approaches} queues={[8, 3, 12, 5]} green={0} />
      <IntersectionView junction="5th and Main" camera="asset:/gallery/assets/scope.mp4" approaches={sample.approaches} queues={[8, 3, 12, 5]} green={2} variant="bare" />
    </View>
  );
}
