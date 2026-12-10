import { View } from "nsh";
import { QualitySelector } from "ely/media";
import { sample } from "../samples/media";

/** 1982 QualitySelector: the picture quality: auto and each resolution as cards with the data an hour costs and a tag for HD and 4K, the playing one marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <QualitySelector qualities={sample.qualities} costs={sample.quality_costs} tags={sample.quality_tags} />
      <QualitySelector qualities={sample.qualities} costs={sample.quality_costs} tags={sample.quality_tags} value={2} variant="list" />
    </View>
  );
}
