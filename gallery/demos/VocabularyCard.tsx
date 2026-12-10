import { View } from "nsh";
import { VocabularyCard } from "ely/education";
import { sample } from "../samples/education";

/** 0943 VocabularyCard: one word to learn: the word large, how it sounds, a key that plays it, its part of speech, meaning and an example in a list, and a key that saves it to the learner's list. */
export function Demo() {
  return (
    <View class="gap-6">
      <VocabularyCard word={sample.words[0]} sound={sample.word_sounds[0]} facts={sample.word_facts} />
      <VocabularyCard word={sample.words[0]} sound={sample.word_sounds[0]} facts={sample.word_facts} saved={true} variant="cells" />
    </View>
  );
}
