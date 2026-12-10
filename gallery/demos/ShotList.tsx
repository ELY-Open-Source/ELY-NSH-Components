import { View } from "nsh";
import { ShotList } from "ely/video";
import { sample } from "../samples/video";

/** 1462 ShotList: the day's shots to tick off, each with its size and lens, and how many are done. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShotList shots={sample.shots} specs={sample.shot_specs} done={sample.shots_done} />
      <ShotList shots={sample.shots} specs={sample.shot_specs} done={sample.shots_done} variant="card" />
    </View>
  );
}
