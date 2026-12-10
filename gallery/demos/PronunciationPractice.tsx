import { View } from "nsh";
import { PronunciationPractice } from "ely/education";
import { sample } from "../samples/education";

/** 0944 PronunciationPractice: saying a phrase aloud: the phrase and how it sounds, the learner's last take as a waveform, a key held to record, and the match score on a lamp bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <PronunciationPractice phrase={sample.phrases[0]} sound={sample.phrase_sounds[0]} peaks={sample.take_peaks} score={0.72} />
      <PronunciationPractice phrase={sample.phrases[1]} sound={sample.phrase_sounds[1]} peaks={sample.take_peaks} score={0.41} variant="ink" />
    </View>
  );
}
