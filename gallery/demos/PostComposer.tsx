import { View } from "nsh";
import { PostComposer } from "ely/social";
import { sample } from "../samples/social";

/** 1863 PostComposer: where a post is written: the writer's avatar beside the text with a character count, tools for photo, file, emoji and place, who may see it, and the post key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PostComposer author={sample.people[0]} placeholder={sample.post_hint} max={280} audiences={sample.audiences} />
      <PostComposer author={sample.people[1]} placeholder={sample.post_hint} max={500} audiences={sample.audiences} variant="bare" />
    </View>
  );
}
