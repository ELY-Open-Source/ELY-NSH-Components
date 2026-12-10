import { View } from "nsh";
import { CmsArticleList } from "ely/media";
import { sample } from "../samples/media";

/** 2052 CmsArticleList: the newsroom's stories: a search, a state filter and a sort over a ledger of title, author, section, state and time, paged. */
export function Demo() {
  return (
    <View class="gap-6">
      <CmsArticleList rows={sample.stories} pages={4} />
      <CmsArticleList rows={sample.stories} pages={1} variant="striped" />
    </View>
  );
}
