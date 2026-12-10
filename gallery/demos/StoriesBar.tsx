import { View } from "nsh";
import { StoriesBar } from "ely/social";
import { sample } from "../samples/social";

/** 1872 StoriesBar: the stories along the top of a feed: an add key for your own, then each person's avatar and name, a lamp on those not yet seen. */
export function Demo() {
  return (
    <View class="gap-6">
      <StoriesBar names={sample.people} unseen={[0, 2, 3]} />
      <StoriesBar names={sample.people} unseen={[1]} variant="square" />
    </View>
  );
}
