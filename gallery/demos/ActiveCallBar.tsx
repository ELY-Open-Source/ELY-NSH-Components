import { View } from "nsh";
import { ActiveCallBar } from "ely/social";
import { sample } from "../samples/social";

/** 1921 ActiveCallBar: the bar that holds a call while you look elsewhere: a live lamp, who you are with and for how long, a press that returns to the call, and an end key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ActiveCallBar name={sample.people[0]} seconds={192} />
      <ActiveCallBar name={sample.group_name} seconds={3725} variant="accent" />
    </View>
  );
}
