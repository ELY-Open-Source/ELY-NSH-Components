import { View } from "nsh";
import { HandRaiseQueue } from "ely/social";
import { sample } from "../samples/social";

/** 1933 HandRaiseQueue: the raised hands waiting, in the order raised: each person's place, name and how long they have waited, an invite-to-speak and a lower key, and lower-all. */
export function Demo() {
  return (
    <View class="gap-6">
      <HandRaiseQueue names={sample.people} waits={sample.waits} />
      <HandRaiseQueue names={sample.people} waits={sample.waits} variant="accent" />
    </View>
  );
}
