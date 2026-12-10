import { View } from "nsh";
import { HashtagHeader } from "ely/social";
import { sample } from "../samples/social";

/** 1875 HashtagHeader: the top of a hashtag's page: the tag set large, its post figures, a follow key, and related tags to jump to. */
export function Demo() {
  return (
    <View class="gap-6">
      <HashtagHeader tag={sample.hashtag} figures={sample.hashtag_figures} related={sample.related_tags} />
      <HashtagHeader tag={sample.hashtag} figures={sample.hashtag_figures} related={sample.related_tags} variant="ink" />
    </View>
  );
}
