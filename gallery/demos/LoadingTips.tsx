import { View } from "nsh";
import { LoadingTips } from "ely/game";
import { sample } from "../samples/game";

/** 2095 LoadingTips: tips shown while loading: the tip, its place in the run, dots to pick one, and a key for the next, a spinner turning beside them. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoadingTips tips={sample.tips} />
      <LoadingTips tips={sample.tips} value={2} variant="bars" />
    </View>
  );
}
