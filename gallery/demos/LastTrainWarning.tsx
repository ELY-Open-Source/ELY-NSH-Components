import { View } from "nsh";
import { LastTrainWarning } from "ely/travel";
import { sample } from "../samples/travel";

/** 1765 LastTrainWarning: the last train home: how long until it leaves, a warning to set off, and a link to the night bus. */
export function Demo() {
  return (
    <View class="gap-6">
      <LastTrainWarning departs={sample.last_train} line={sample.last_line} />
      <LastTrainWarning departs={sample.last_train} line={sample.last_line} variant="inline" />
    </View>
  );
}
