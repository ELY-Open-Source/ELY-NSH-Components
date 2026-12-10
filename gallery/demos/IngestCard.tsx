import { View } from "nsh";
import { IngestCard } from "ely/video";
import { sample } from "../samples/video";

/** 1430 IngestCard: a camera card to offload: the card with its fill, what is on it, a box to verify checksums, and a key to offload. */
export function Demo() {
  return (
    <View class="gap-6">
      <IngestCard card="A CAM 004" used={72} facts={sample.card_facts} checked />
      <IngestCard card="B CAM 002" used={35} facts={sample.card_facts} variant="rail" />
    </View>
  );
}
