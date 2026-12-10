import { View } from "nsh";
import { TagsInput } from "ely/media";
import { sample } from "../samples/media";

/** 2017 TagsInput: a video's tags: chips with remove keys and an add field, suggested tags to add with one press, and how many of the limit are used. */
export function Demo() {
  return (
    <View class="gap-6">
      <TagsInput tags={sample.tags} suggestions={sample.tag_suggestions} limit={15} />
      <TagsInput tags={sample.tags} suggestions={sample.tag_suggestions} limit={15} variant="accent" />
    </View>
  );
}
