import { View } from "nsh";
import { ChordGenerator } from "ely/audio";
import { sample } from "../samples/audio";

/** 1326 ChordGenerator: chords to play with one finger: the song key, a voicing choice, the chord pads, and the notes of the chord played last. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChordGenerator keys={sample.song_keys} chords={sample.chord_symbols} notes={sample.chord_notes} />
      <ChordGenerator keys={sample.song_keys} key={2} chords={sample.chord_symbols} notes={sample.chord_notes} variant="ink" />
    </View>
  );
}
