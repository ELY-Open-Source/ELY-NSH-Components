import { View } from "nsh";
import { TrainSearch } from "ely/travel";
import { sample } from "../samples/travel";

/** 1798 TrainSearch: searching trains: the stations from and to, the day and time, a switch for a return, a railcard, and a key to search. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrainSearch from={sample.train_from} to={sample.train_to} date={sample.train_day} time={sample.train_time} />
      <TrainSearch from={sample.train_from} to={sample.train_to} date={sample.train_day} time={sample.train_time} checked variant="bare" />
    </View>
  );
}
