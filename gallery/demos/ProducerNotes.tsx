import { View } from "nsh";
import { ProducerNotes } from "ely/video";
import { sample } from "../samples/video";

/** 1498 ProducerNotes: the producer's running notes for the show, with a lamp while on air. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProducerNotes notes={sample.producer_notes} live />
      <ProducerNotes notes={sample.producer_notes} variant="floating" />
    </View>
  );
}
