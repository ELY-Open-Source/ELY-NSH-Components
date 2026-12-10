import { View } from "nsh";
import { BehaviorTracker } from "ely/education";
import { sample } from "../samples/education";

/** 1003 BehaviorTracker: logging conduct in class: the student picked, keys for the praised and the flagged behaviours, the points this week as bars, and the log of what was recorded and when. */
export function Demo() {
  return (
    <View class="gap-6">
      <BehaviorTracker students={sample.class_names.slice(0, 4)} week={sample.behavior_week} actors={sample.behavior_actors} actions={sample.behavior_actions} times={sample.behavior_times} />
      <BehaviorTracker students={sample.class_names.slice(0, 4)} week={sample.behavior_week} actors={sample.behavior_actors} actions={sample.behavior_actions} times={sample.behavior_times} variant="lines" />
    </View>
  );
}
