import { View } from "nsh";
import { PodcastCard } from "ely/media";
import { sample } from "../samples/media";

/** 1995 PodcastCard: a show on a card: its square art, the host, a description folded to three lines, its category and episode count, and a follow key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PodcastCard art={sample.art} title={sample.shows[0]} host={sample.hosts[0]} about={sample.about} category={sample.categories[0]} episodes={142} />
      <PodcastCard art={sample.art} title={sample.shows[1]} host={sample.hosts[1]} about={sample.about} category={sample.categories[1]} episodes={36} variant="rail" />
    </View>
  );
}
