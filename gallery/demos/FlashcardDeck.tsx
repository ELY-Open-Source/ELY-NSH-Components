import { View } from "nsh";
import { FlashcardDeck } from "ely/education";
import { sample } from "../samples/education";

/** 0941 FlashcardDeck: studying a deck card by card: the prompt on the card, a key that turns it to the answer, grade keys once it is turned, and dots for where the learner is in the deck. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlashcardDeck fronts={sample.card_fronts} backs={sample.card_backs} />
      <FlashcardDeck fronts={sample.card_fronts} backs={sample.card_backs} variant="ink" />
    </View>
  );
}
