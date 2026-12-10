import { View } from "nsh";
import { Byline } from "ely/media";
import { sample } from "../samples/media";

/** 1959 Byline: who wrote a story: the author's photo, name and role, when it was published and updated, and a follow key. */
export function Demo() {
  return (
    <View class="gap-6">
      <Byline author={sample.authors[0]} role={sample.roles[0]} src={sample.avatar} published={sample.published} updated={sample.updated} />
      <Byline author={sample.authors[1]} role={sample.roles[1]} published={sample.published} following={true} variant="accent" />
    </View>
  );
}
