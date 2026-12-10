import { View } from "nsh";
import { NewPostsPill } from "ely/social";
import { sample } from "../samples/social";

/** 1878 NewPostsPill: the pill that drops in over a feed when new posts wait: the newest authors' avatars, the count, and an up arrow that brings them in. */
export function Demo() {
  return (
    <View class="gap-6">
      <NewPostsPill count={5} authors={sample.people} />
      <NewPostsPill count={23} authors={sample.people} variant="accent" />
    </View>
  );
}
