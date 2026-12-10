import { View } from "nsh";
import { TopStories } from "ely/media";
import { sample } from "../samples/media";

/** 1964 TopStories: the lead stories: the first large with its picture and standfirst, the rest as cards in as many columns as fit. */
export function Demo() {
  return (
    <View class="gap-6">
      <TopStories headlines={sample.headlines} sections={sample.sections} src={sample.photo} standfirst={sample.standfirst} />
      <TopStories headlines={sample.headlines} sections={sample.sections} src={sample.photo} standfirst={sample.standfirst} variant="masonry" />
    </View>
  );
}
